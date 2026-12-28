use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use omnipatch_core::checksum::ChecksumType;
use omnipatch_core::throttle::PacingConfig;
use omnipatch_midi::{
    HardwareInterfaceFamily, MidiError, MidiPortDescriptor, MidiTransport, VirtualTransport,
};

use crate::layout::MetroHub;
use crate::store::{ParamValue, ParameterStore};
use crate::widget::{ParameterDef, WidgetType};

/// Direction of a logged MIDI hardware packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MidiDirection {
    Tx,
    Rx,
}

impl MidiDirection {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Tx => "TX",
            Self::Rx => "RX",
        }
    }
}

/// Single entry in the live MIDI TX/RX hex monitor ring buffer.
#[derive(Debug, Clone)]
pub struct MidiLogEntry {
    pub direction: MidiDirection,
    pub port_label: String,
    pub summary: String,
    pub hex_bytes: String,
}

/// Connection & addressing configuration for an active hardware editor session.
#[derive(Debug, Clone)]
pub struct MidiConnectionConfig {
    pub output_port_id: Option<String>,
    pub input_port_id: Option<String>,
    /// Zero-indexed MIDI channel (`0..=15` corresponding to display channels `1..=16`).
    pub channel: u8,
    /// SysEx device ID (`0..=127`, commonly `0x10` for Roland or `0x00` for Yamaha/Korg).
    pub device_id: u8,
    /// Transmit parameter edits live as controls move.
    pub live_tx: bool,
    /// Apply incoming hardware MIDI CC/NRPN/SysEx directly to the editor UI.
    pub live_rx: bool,
}

impl Default for MidiConnectionConfig {
    fn default() -> Self {
        Self {
            output_port_id: None,
            input_port_id: None,
            channel: 0,
            device_id: 0x10,
            live_tx: true,
            live_rx: true,
        }
    }
}

/// Per-channel stateful NRPN decoder for incoming hardware streams.
#[derive(Debug, Default, Clone)]
struct NrpnRxState {
    nrpn_msb: Option<u8>,
    nrpn_lsb: Option<u8>,
    data_msb: Option<u8>,
}

/// Bidirectional MIDI CC / NRPN / SysEx communication bridge between any `MetroHub` editor,
/// `ParameterStore`, and a live `MidiTransport` (`OsMidiTransport` via `midir` or `VirtualTransport`).
pub struct EditorMidiEngine {
    transport: Arc<dyn MidiTransport>,
    pub config: MidiConnectionConfig,
    pub input_ports: Vec<MidiPortDescriptor>,
    pub output_ports: Vec<MidiPortDescriptor>,
    pub activity_log: VecDeque<MidiLogEntry>,
    pub tx_count: u64,
    pub rx_count: u64,
    pub last_identity: Option<String>,
    nrpn_rx: HashMap<u8, NrpnRxState>,
}

impl EditorMidiEngine {
    /// Creates an engine backed by native OS MIDI (`midir`) when compiled with `--features native-midi`,
    /// or a realistic multi-hub `VirtualTransport` otherwise.
    pub fn new_default() -> Self {
        #[cfg(feature = "native-midi")]
        let transport: Arc<dyn MidiTransport> =
            Arc::new(omnipatch_midi::OsMidiTransport::new("OmniPatch Studio"));
        #[cfg(not(feature = "native-midi"))]
        let transport: Arc<dyn MidiTransport> = Arc::new(VirtualTransport::demo_multi_hub_studio());

        Self::with_transport(transport)
    }

    /// Creates an engine using an explicit transport (e.g. `VirtualTransport` for tests/offline sims).
    pub fn with_transport(transport: Arc<dyn MidiTransport>) -> Self {
        let mut engine = Self {
            transport,
            config: MidiConnectionConfig::default(),
            input_ports: Vec::new(),
            output_ports: Vec::new(),
            activity_log: VecDeque::with_capacity(64),
            tx_count: 0,
            rx_count: 0,
            last_identity: None,
            nrpn_rx: HashMap::new(),
        };
        engine.rescan_ports();
        engine
    }

    /// Refreshes available MIDI Input & Output ports and auto-selects the first port if none is active.
    pub fn rescan_ports(&mut self) {
        self.input_ports = self.transport.list_inputs().unwrap_or_default();
        self.output_ports = self.transport.list_outputs().unwrap_or_default();

        if self.config.output_port_id.is_none() {
            self.config.output_port_id = self.output_ports.first().map(|p| p.id.clone());
        }
        if self.config.input_port_id.is_none() {
            if let Some(first_in) = self.input_ports.first().map(|p| p.id.clone()) {
                let _ = self.select_input_port(Some(first_in));
            }
        }
    }

    /// Selects the active MIDI output port.
    pub fn select_output_port(&mut self, port_id: Option<String>) {
        self.config.output_port_id = port_id;
    }

    /// Selects and opens the active MIDI input port listener for real-time RX sync.
    pub fn select_input_port(&mut self, port_id: Option<String>) -> Result<(), MidiError> {
        if let Some(ref pid) = port_id {
            self.transport.open_input(pid)?;
        }
        self.config.input_port_id = port_id;
        Ok(())
    }

    pub fn active_output_name(&self) -> String {
        self.config
            .output_port_id
            .as_deref()
            .and_then(|id| self.output_ports.iter().find(|p| p.id == id))
            .map(|p| p.name.clone())
            .unwrap_or_else(|| "No MIDI Output".to_string())
    }

    pub fn active_input_name(&self) -> String {
        self.config
            .input_port_id
            .as_deref()
            .and_then(|id| self.input_ports.iter().find(|p| p.id == id))
            .map(|p| p.name.clone())
            .unwrap_or_else(|| "No MIDI Input".to_string())
    }

    fn active_output_pacing(&self) -> PacingConfig {
        self.config
            .output_port_id
            .as_deref()
            .and_then(|id| self.output_ports.iter().find(|p| p.id == id))
            .map(|p| p.interface_family.recommended_pacing())
            .unwrap_or_else(|| HardwareInterfaceFamily::ClassCompliantGeneric.recommended_pacing())
    }

    fn push_log(&mut self, direction: MidiDirection, port_label: String, summary: String, bytes: &[u8]) {
        if self.activity_log.len() >= 64 {
            self.activity_log.pop_front();
        }
        self.activity_log.push_back(MidiLogEntry {
            direction,
            port_label,
            summary,
            hex_bytes: format_hex(bytes),
        });
    }

    /// Sends raw MIDI/SysEx bytes out the active output port using interface-aware SysEx pacing.
    pub fn send_raw(&mut self, summary: impl Into<String>, data: &[u8]) -> Result<(), MidiError> {
        let Some(port_id) = self.config.output_port_id.clone() else {
            return Err(MidiError::PortNotFound("No MIDI output port selected".into()));
        };
        let pacing = self.active_output_pacing();
        self.transport.send_paced(&port_id, data, &pacing)?;
        self.tx_count += 1;
        let port_name = self.active_output_name();
        self.push_log(MidiDirection::Tx, port_name, summary.into(), data);
        Ok(())
    }

    /// Encodes a parameter value into one or more wire-ready MIDI packets (CC, 4-packet NRPN, or SysEx).
    pub fn encode_parameter_messages(
        param: &ParameterDef,
        value: &ParamValue,
        channel: u8,
        device_id: u8,
        sysex_prefix: &[u8],
    ) -> Vec<Vec<u8>> {
        let ch = channel & 0x0F;
        let (val_7bit, val_raw_u14) = scale_param_to_midi(param, value);

        // 1. Standard 7-bit MIDI Control Change
        if let Some(cc) = param.midi_cc() {
            return vec![vec![0xB0 | ch, cc & 0x7F, val_7bit]];
        }

        // 2. 14-bit / 7-bit NRPN (CC 99 MSB, CC 98 LSB, CC 6 Data MSB, CC 38 Data LSB)
        if let Some(nrpn) = param.midi_nrpn() {
            let nrpn_msb = ((nrpn >> 7) & 0x7F) as u8;
            let nrpn_lsb = (nrpn & 0x7F) as u8;
            let data_msb = if val_raw_u14 > 127 {
                ((val_raw_u14 >> 7) & 0x7F) as u8
            } else {
                val_7bit
            };
            let data_lsb = if val_raw_u14 > 127 {
                (val_raw_u14 & 0x7F) as u8
            } else {
                0
            };
            return vec![
                vec![0xB0 | ch, 99, nrpn_msb],
                vec![0xB0 | ch, 98, nrpn_lsb],
                vec![0xB0 | ch, 6, data_msb],
                vec![0xB0 | ch, 38, data_lsb],
            ];
        }

        // 3. Manufacturer SysEx Parameter Change (`sysex_addr` + profile header)
        if let Some(addr_str) = param.sysex_addr() {
            let addr_bytes = parse_hex_bytes(addr_str);
            if !addr_bytes.is_empty() {
                let mut pkt = Vec::with_capacity(16);
                if !sysex_prefix.is_empty() && sysex_prefix[0] == 0xF0 {
                    pkt.extend_from_slice(sysex_prefix);
                } else {
                    pkt.push(0xF0);
                    pkt.push(0x7D); // Educational/Universal fallback if profile lacks mfg ID
                    pkt.push(device_id & 0x7F);
                }
                let payload_start = pkt.len();
                pkt.extend_from_slice(&addr_bytes);
                pkt.push(val_7bit);
                // Append Roland 7-bit checksum automatically for Roland DT1 packets (mfg 0x41)
                if pkt.get(1) == Some(&0x41) {
                    if let Some(cs) = ChecksumType::Roland.calculate(&pkt[payload_start..]) {
                        pkt.push(cs);
                    }
                }
                pkt.push(0xF7);
                return vec![pkt];
            }
        }

        Vec::new()
    }

    /// Transmits a single parameter change from the active `MetroHub` out to hardware.
    pub fn send_param_change(
        &mut self,
        hub: &MetroHub,
        param_id: &str,
        value: &ParamValue,
    ) -> Result<usize, MidiError> {
        let Some(param) = find_hub_param(hub, param_id) else {
            return Ok(0);
        };
        let sysex_prefix = parse_sysex_prefix(&hub.sysex_summary, self.config.device_id);
        let packets = Self::encode_parameter_messages(
            param,
            value,
            self.config.channel,
            self.config.device_id,
            &sysex_prefix,
        );
        let badge = param.midi_badge().unwrap_or_else(|| "MIDI".to_string());
        let val_str = format_param_value(value);
        let summary = format!("{badge} · {} = {val_str}", param.name);

        let mut sent = 0;
        for pkt in packets {
            self.send_raw(summary.clone(), &pkt)?;
            sent += 1;
        }
        Ok(sent)
    }

    /// Drains UI-initiated parameter edits from `ParameterStore` and transmits them if `live_tx` is on.
    pub fn flush_store_changes(&mut self, hub: &MetroHub, store: &ParameterStore) -> usize {
        let pending = store.drain_pending_tx();
        if !self.config.live_tx || self.config.output_port_id.is_none() {
            return 0;
        }
        let mut total = 0;
        for (param_id, val) in pending {
            if let Ok(n) = self.send_param_change(hub, &param_id, &val) {
                total += n;
            }
        }
        total
    }

    /// Transmits every MIDI-mapped parameter in the current `MetroHub` as a complete patch dump.
    pub fn send_full_patch_dump(
        &mut self,
        hub: &MetroHub,
        store: &ParameterStore,
    ) -> Result<usize, MidiError> {
        let sysex_prefix = parse_sysex_prefix(&hub.sysex_summary, self.config.device_id);
        let mut count = 0usize;
        for col in &hub.columns {
            for p in &col.parameters {
                if p.midi_cc().is_none() && p.midi_nrpn().is_none() && p.sysex_addr().is_none() {
                    continue;
                }
                let val = store.get(&p.id).unwrap_or_else(|| default_param_value(p));
                let packets = Self::encode_parameter_messages(
                    p,
                    &val,
                    self.config.channel,
                    self.config.device_id,
                    &sysex_prefix,
                );
                let badge = p.midi_badge().unwrap_or_else(|| "DUMP".to_string());
                for pkt in packets {
                    self.send_raw(format!("DUMP {badge} · {}", p.name), &pkt)?;
                    count += 1;
                }
            }
        }
        Ok(count)
    }

    /// Sends Bank Select (CC 0 MSB + CC 32 LSB) followed by Program Change (`0xC0 | ch`).
    pub fn send_program_change(
        &mut self,
        bank_msb: u8,
        bank_lsb: u8,
        program: u8,
    ) -> Result<(), MidiError> {
        let ch = self.config.channel & 0x0F;
        self.send_raw(format!("BANK MSB {bank_msb}"), &[0xB0 | ch, 0, bank_msb & 0x7F])?;
        self.send_raw(format!("BANK LSB {bank_lsb}"), &[0xB0 | ch, 32, bank_lsb & 0x7F])?;
        self.send_raw(
            format!("PROGRAM CHANGE {:03}", program + 1),
            &[0xC0 | ch, program & 0x7F],
        )?;
        Ok(())
    }

    /// Sends Universal MIDI Device Identity Request (`F0 7E 7F 06 01 F7`).
    pub fn send_device_inquiry(&mut self) -> Result<(), MidiError> {
        let req = [0xF0, 0x7E, 0x7F, 0x06, 0x01, 0xF7];
        self.send_raw("UNIVERSAL DEVICE INQUIRY", &req)
    }

    /// Sends All Notes Off (CC 123) and All Sound Off (CC 120) on the active MIDI channel.
    pub fn send_panic(&mut self) -> Result<(), MidiError> {
        let ch = self.config.channel & 0x0F;
        self.send_raw("PANIC · ALL NOTES OFF (CC 123)", &[0xB0 | ch, 123, 0])?;
        self.send_raw("PANIC · ALL SOUND OFF (CC 120)", &[0xB0 | ch, 120, 0])?;
        Ok(())
    }

    /// Polls buffered incoming hardware MIDI/SysEx packets from the active input port,
    /// updates `ParameterStore` via `set_from_midi` (zero echo!), and logs every packet.
    pub fn poll_incoming(&mut self, hub: &MetroHub, store: &ParameterStore) -> usize {
        if !self.config.live_rx {
            return 0;
        }
        let Some(port_id) = self.config.input_port_id.clone() else {
            return 0;
        };
        let packets = self.transport.drain_incoming(&port_id);
        let mut applied = 0;
        for pkt in packets {
            if self.process_incoming_packet(hub, store, &pkt) {
                applied += 1;
            }
        }
        applied
    }

    /// Decodes a single raw incoming MIDI/SysEx packet and applies it to `ParameterStore`.
    pub fn process_incoming_packet(
        &mut self,
        hub: &MetroHub,
        store: &ParameterStore,
        data: &[u8],
    ) -> bool {
        if data.is_empty() {
            return false;
        }
        self.rx_count += 1;
        let in_name = self.active_input_name();

        // 1. SysEx Messages (Identity Reply or Parameter Update)
        if data[0] == 0xF0 && *data.last().unwrap_or(&0) == 0xF7 {
            if data.len() >= 12 && data[1] == 0x7E && data[3] == 0x06 && data[4] == 0x02 {
                let mfg = data[5];
                let fam = u16::from(data[6]) | (u16::from(data[7]) << 7);
                let mem = u16::from(data[8]) | (u16::from(data[9]) << 7);
                let id_str = format!("ID REPLY · MFG 0x{mfg:02X} · FAM 0x{fam:04X} · MEM 0x{mem:04X}");
                self.last_identity = Some(id_str.clone());
                self.push_log(MidiDirection::Rx, in_name, id_str, data);
                return true;
            }
            self.push_log(
                MidiDirection::Rx,
                in_name,
                format!("SYSEX RX ({} bytes)", data.len()),
                data,
            );
            return true;
        }

        let status = data[0] & 0xF0;
        let ch = data[0] & 0x0F;

        // 2. MIDI Control Change (0xB0) — includes stateful NRPN decoding!
        if status == 0xB0 && data.len() >= 3 {
            let cc = data[1] & 0x7F;
            let val = data[2] & 0x7F;

            // NRPN sequence tracking (CC 99 / 98 / 6 / 38)
            match cc {
                99 => {
                    let st = self.nrpn_rx.entry(ch).or_default();
                    st.nrpn_msb = Some(val);
                    st.data_msb = None;
                    return false;
                }
                98 => {
                    let st = self.nrpn_rx.entry(ch).or_default();
                    st.nrpn_lsb = Some(val);
                    st.data_msb = None;
                    return false;
                }
                6 => {
                    let nrpn_num = self.nrpn_rx.get(&ch).and_then(|st| {
                        Some(((u16::from(st.nrpn_msb?)) << 7) | u16::from(st.nrpn_lsb?))
                    });
                    if let Some(nrpn) = nrpn_num {
                        if let Some(st) = self.nrpn_rx.get_mut(&ch) {
                            st.data_msb = Some(val);
                        }
                        if let Some(param) = find_hub_param_by_nrpn(hub, nrpn) {
                            let decoded = decode_midi_to_param(param, val);
                            store.set_from_midi(&param.id, decoded.clone());
                            self.push_log(
                                MidiDirection::Rx,
                                in_name,
                                format!("NRPN {nrpn} · {} = {}", param.name, format_param_value(&decoded)),
                                data,
                            );
                            return true;
                        }
                    }
                }
                38 => {
                    // Ignore trailing Data Entry LSB after MSB already decoded 7-bit NRPN
                    return false;
                }
                _ => {}
            }

            // Standard CC match against active MetroHub parameters (filtered to active channel)
            if ch == self.config.channel {
                if let Some(param) = find_hub_param_by_cc(hub, cc) {
                    let decoded = decode_midi_to_param(param, val);
                    store.set_from_midi(&param.id, decoded.clone());
                    self.push_log(
                        MidiDirection::Rx,
                        in_name,
                        format!("CC {cc} · {} = {}", param.name, format_param_value(&decoded)),
                        data,
                    );
                    return true;
                }
            }

            self.push_log(
                MidiDirection::Rx,
                in_name,
                format!("CH {:02} CC {cc} = {val}", ch + 1),
                data,
            );
            return false;
        }

        // 3. Program Change (0xC0)
        if status == 0xC0 && data.len() >= 2 {
            let prog = data[1] & 0x7F;
            self.push_log(
                MidiDirection::Rx,
                in_name,
                format!("CH {:02} PROGRAM {:03}", ch + 1, prog + 1),
                data,
            );
            return true;
        }

        self.push_log(MidiDirection::Rx, in_name, "MIDI RX".to_string(), data);
        false
    }
}

fn find_hub_param<'a>(hub: &'a MetroHub, id: &str) -> Option<&'a ParameterDef> {
    hub.columns
        .iter()
        .flat_map(|c| c.parameters.iter())
        .find(|p| p.id == id)
}

fn find_hub_param_by_cc(hub: &MetroHub, cc: u8) -> Option<&ParameterDef> {
    hub.columns
        .iter()
        .flat_map(|c| c.parameters.iter())
        .find(|p| p.midi_cc() == Some(cc))
}

fn find_hub_param_by_nrpn(hub: &MetroHub, nrpn: u16) -> Option<&ParameterDef> {
    hub.columns
        .iter()
        .flat_map(|c| c.parameters.iter())
        .find(|p| p.midi_nrpn() == Some(nrpn))
}

fn scale_param_to_midi(param: &ParameterDef, value: &ParamValue) -> (u8, u16) {
    match &param.widget {
        WidgetType::Toggle { .. } | WidgetType::Footswitch { .. } => {
            let on = value.as_bool().unwrap_or(false);
            let v = if on { 127 } else { 0 };
            (v, u16::from(v))
        }
        WidgetType::SegmentGroup { options } | WidgetType::RoutingMatrix { topologies: options } => {
            let idx = value
                .as_i64()
                .map(|v| v.max(0) as usize)
                .or_else(|| {
                    value
                        .as_str()
                        .and_then(|s| options.iter().position(|o| o.eq_ignore_ascii_case(s)))
                })
                .unwrap_or(0);
            let v = (idx as u8).min(127);
            (v, u16::from(v))
        }
        WidgetType::Slider { min, max, .. } => {
            let raw = value.as_i64().unwrap_or(*min).clamp(*min, *max);
            let v7 = if *min >= 0 && *max <= 127 {
                raw as u8
            } else if *max > *min {
                let norm = (raw - *min) as f64 / (*max - *min) as f64;
                (norm * 127.0).round().clamp(0.0, 127.0) as u8
            } else {
                0
            };
            let v14 = (raw - *min).clamp(0, 16383) as u16;
            (v7, v14)
        }
        WidgetType::FaderStrip { min_db, max_db, .. } => {
            let raw = value.as_i64().unwrap_or(0).clamp(*min_db, *max_db);
            let norm = if *max_db > *min_db {
                (raw - *min_db) as f64 / (*max_db - *min_db) as f64
            } else {
                0.75
            };
            let v7 = (norm * 127.0).round().clamp(0.0, 127.0) as u8;
            (v7, u16::from(v7))
        }
        _ => {
            let v7 = value.as_i64().unwrap_or(0).clamp(0, 127) as u8;
            (v7, u16::from(v7))
        }
    }
}

fn decode_midi_to_param(param: &ParameterDef, midi_val: u8) -> ParamValue {
    match &param.widget {
        WidgetType::Toggle { .. } | WidgetType::Footswitch { .. } => {
            ParamValue::Boolean(midi_val >= 64)
        }
        WidgetType::SegmentGroup { options } | WidgetType::RoutingMatrix { topologies: options } => {
            if options.is_empty() {
                ParamValue::Integer(i64::from(midi_val))
            } else {
                let idx = if (midi_val as usize) < options.len() {
                    midi_val as usize
                } else {
                    ((f64::from(midi_val) / 127.0) * (options.len() - 1) as f64).round() as usize
                };
                ParamValue::Integer(idx.min(options.len() - 1) as i64)
            }
        }
        WidgetType::Slider { min, max, .. } => {
            if *min >= 0 && *max <= 127 {
                ParamValue::Integer(i64::from(midi_val).clamp(*min, *max))
            } else {
                let scaled = *min as f64 + (f64::from(midi_val) / 127.0) * (*max - *min) as f64;
                ParamValue::Integer(scaled.round() as i64)
            }
        }
        WidgetType::FaderStrip { min_db, max_db, .. } => {
            let scaled = *min_db as f64 + (f64::from(midi_val) / 127.0) * (*max_db - *min_db) as f64;
            ParamValue::Integer(scaled.round() as i64)
        }
        _ => ParamValue::Integer(i64::from(midi_val)),
    }
}

fn default_param_value(p: &ParameterDef) -> ParamValue {
    match &p.widget {
        WidgetType::Toggle { .. } | WidgetType::Footswitch { .. } => {
            ParamValue::Boolean(p.default_value.as_bool().unwrap_or(false))
        }
        WidgetType::SegmentGroup { options } | WidgetType::RoutingMatrix { topologies: options } => {
            let idx = p
                .default_value
                .as_str()
                .and_then(|s| options.iter().position(|o| o.eq_ignore_ascii_case(s)))
                .or_else(|| p.default_value.as_u64().map(|n| n as usize))
                .unwrap_or(0);
            ParamValue::Integer(idx as i64)
        }
        WidgetType::Slider { min, .. } => {
            ParamValue::Integer(p.default_value.as_i64().unwrap_or(*min))
        }
        _ => ParamValue::Integer(p.default_value.as_i64().unwrap_or(0)),
    }
}

fn format_param_value(val: &ParamValue) -> String {
    match val {
        ParamValue::Integer(v) => v.to_string(),
        ParamValue::Float(f) => format!("{f:.1}"),
        ParamValue::Boolean(b) => if *b { "ON" } else { "OFF" }.to_string(),
        ParamValue::Text(s) => s.clone(),
        ParamValue::IntList(list) => format!("{list:?}"),
    }
}

fn parse_hex_bytes(s: &str) -> Vec<u8> {
    s.split(|c: char| !c.is_ascii_hexdigit() && c != 'x' && c != 'X')
        .filter_map(|tok| {
            let cleaned = tok.strip_prefix("0x").or_else(|| tok.strip_prefix("0X")).unwrap_or(tok);
            if cleaned.is_empty() || cleaned.len() > 2 {
                return None;
            }
            u8::from_str_radix(cleaned, 16).ok()
        })
        .collect()
}

fn parse_sysex_prefix(summary: &str, device_id: u8) -> Vec<u8> {
    let bytes = parse_hex_bytes(summary);
    if bytes.is_empty() {
        return Vec::new();
    }
    if bytes[0] == 0xF0 {
        bytes
    } else {
        let mut out = vec![0xF0, bytes[0], device_id & 0x7F];
        if bytes.len() > 1 {
            out.extend_from_slice(&bytes[1..]);
        }
        out
    }
}

pub fn format_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}
