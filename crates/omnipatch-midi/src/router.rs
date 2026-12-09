use std::collections::HashMap;
use std::sync::Arc;

use omnipatch_core::throttle::PacingConfig;
use serde::{Deserialize, Serialize};

use crate::transport::{MidiPortDescriptor, MidiTransport, VirtualTransport};
use crate::MidiError;

/// Channel filtering and remapping behavior for a MIDI route.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelMap {
    /// Forward all MIDI channels (`1..=16`) unchanged.
    #[default]
    PassAll,
    /// Only forward channels whose bit (`1 << (ch - 1)`) is set in the 16-bit mask.
    FilterMask(u16),
    /// Rewrite every incoming channel voice message onto a single destination channel (`1..=16`).
    RemapTo(u8),
    /// Only forward messages from `source_channel` (`1..=16`) and rewrite them to `target_channel`.
    FilterAndRemap {
        source_channel: u8,
        target_channel: u8,
    },
}

impl ChannelMap {
    /// Short Metro cell badge shown inside the N×M Patchbay Matrix.
    pub fn matrix_label(&self) -> String {
        match *self {
            Self::PassAll => "ALL".to_string(),
            Self::FilterMask(mask) => {
                if mask == 0xFFFF {
                    "ALL".to_string()
                } else {
                    format!("{} CH", mask.count_ones())
                }
            }
            Self::RemapTo(ch) => format!("→ CH {:02}", ch.clamp(1, 16)),
            Self::FilterAndRemap {
                source_channel,
                target_channel,
            } => format!("{:02}→{:02}", source_channel.clamp(1, 16), target_channel.clamp(1, 16)),
        }
    }

    /// Applies this channel mapping to a 1-based MIDI channel (`1..=16`).
    /// Returns `Some(dest_channel_1based)` if allowed, or `None` if filtered out.
    pub fn apply(&self, incoming_channel_1based: u8) -> Option<u8> {
        let ch = incoming_channel_1based.clamp(1, 16);
        match *self {
            Self::PassAll => Some(ch),
            Self::FilterMask(mask) => {
                if (mask & (1u16 << (ch - 1))) != 0 {
                    Some(ch)
                } else {
                    None
                }
            }
            Self::RemapTo(target) => Some(target.clamp(1, 16)),
            Self::FilterAndRemap {
                source_channel,
                target_channel,
            } => {
                if ch == source_channel.clamp(1, 16) {
                    Some(target_channel.clamp(1, 16))
                } else {
                    None
                }
            }
        }
    }
}

/// Per-route MIDI message-type filter.
///
/// Defaults to blocking Active Sensing (`0xFE`) so vintage synthesizers and digital mixers
/// aren't flooded with keepalive bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageFilter {
    pub pass_notes_and_cc: bool,
    pub pass_program_change: bool,
    pub pass_sysex: bool,
    pub pass_clock: bool,
    pub pass_transport: bool,
    pub pass_active_sensing: bool,
}

impl Default for MessageFilter {
    fn default() -> Self {
        Self {
            pass_notes_and_cc: true,
            pass_program_change: true,
            pass_sysex: true,
            pass_clock: false,
            pass_transport: false,
            pass_active_sensing: false,
        }
    }
}

impl MessageFilter {
    /// Studio sync preset: passes Clock + Transport alongside Notes/CC/SysEx.
    pub fn with_clock_sync() -> Self {
        Self {
            pass_clock: true,
            pass_transport: true,
            ..Self::default()
        }
    }

    /// Evaluates whether a raw MIDI packet passes this filter.
    pub fn allows(&self, raw: &[u8]) -> bool {
        let Some(&status) = raw.first() else {
            return false;
        };
        match status {
            0xF0 => self.pass_sysex,
            0xF8 => self.pass_clock,
            0xFA | 0xFB | 0xFC | 0xF2 => self.pass_transport,
            0xFE => self.pass_active_sensing,
            0xC0..=0xCF => self.pass_program_change,
            0x80..=0xBF | 0xD0..=0xEF => self.pass_notes_and_cc,
            _ => true,
        }
    }
}

/// A single directed patch route from a MIDI Input Port to a MIDI Output Port.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteRule {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub source_port_id: String,
    pub dest_port_id: String,
    pub channel_map: ChannelMap,
    pub filter: MessageFilter,
    #[serde(default)]
    pub pacing: PacingConfig,
}

impl RouteRule {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        source_port_id: impl Into<String>,
        dest_port_id: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            enabled: true,
            source_port_id: source_port_id.into(),
            dest_port_id: dest_port_id.into(),
            channel_map: ChannelMap::PassAll,
            filter: MessageFilter::default(),
            pacing: PacingConfig::default(),
        }
    }

    pub fn with_channel_map(mut self, map: ChannelMap) -> Self {
        self.channel_map = map;
        self
    }

    pub fn with_filter(mut self, filter: MessageFilter) -> Self {
        self.filter = filter;
        self
    }

    pub fn with_pacing(mut self, pacing: PacingConfig) -> Self {
        self.pacing = pacing;
        self
    }

    /// Transforms an incoming MIDI message according to this route's filter and channel map.
    /// Returns `None` if the message is blocked by the filter or channel mask.
    pub fn transform_message(&self, raw: &[u8]) -> Option<Vec<u8>> {
        if !self.enabled || !self.filter.allows(raw) {
            return None;
        }
        let &status = raw.first()?;
        // Channel Voice Messages (0x80..=0xEF) carry the 0-based channel in the low nibble.
        if (0x80..=0xEF).contains(&status) {
            let incoming_ch = (status & 0x0F) + 1;
            let mapped_ch = self.channel_map.apply(incoming_ch)?;
            let mut out = raw.to_vec();
            out[0] = (status & 0xF0) | ((mapped_ch - 1) & 0x0F);
            Some(out)
        } else {
            Some(raw.to_vec())
        }
    }
}

/// Live traffic counters per MIDI port for UI activity indicators.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct PortTelemetry {
    pub rx_messages: u64,
    pub tx_messages: u64,
    pub sysex_bytes_tx: u64,
    pub last_activity: String,
}

/// Multi-transport N×M Studio MIDI Routing Engine.
pub struct MidiRouter {
    transports: Vec<Arc<dyn MidiTransport>>,
    pub routes: Vec<RouteRule>,
    pub telemetry: HashMap<String, PortTelemetry>,
}

impl Default for MidiRouter {
    fn default() -> Self {
        Self::new()
    }
}

impl MidiRouter {
    pub fn new() -> Self {
        Self {
            transports: Vec::new(),
            routes: Vec::new(),
            telemetry: HashMap::new(),
        }
    }

    /// Registers a transport backend (OS native, Serial MIDI, RTP-MIDI, Legacy USB, or Virtual).
    pub fn register_transport(&mut self, transport: Arc<dyn MidiTransport>) {
        self.transports.push(transport);
    }

    /// Lists all discovered input ports across every registered transport.
    pub fn list_inputs(&self) -> Vec<MidiPortDescriptor> {
        let mut all = Vec::new();
        for t in &self.transports {
            if let Ok(mut ports) = t.list_inputs() {
                all.append(&mut ports);
            }
        }
        all
    }

    /// Lists all discovered output ports across every registered transport.
    pub fn list_outputs(&self) -> Vec<MidiPortDescriptor> {
        let mut all = Vec::new();
        for t in &self.transports {
            if let Ok(mut ports) = t.list_outputs() {
                all.append(&mut ports);
            }
        }
        all
    }

    /// Adds a route rule to the matrix.
    pub fn add_route(&mut self, rule: RouteRule) {
        self.routes.push(rule);
    }

    /// Removes a route by ID.
    pub fn remove_route(&mut self, route_id: &str) -> bool {
        let before = self.routes.len();
        self.routes.retain(|r| r.id != route_id);
        self.routes.len() != before
    }

    /// Finds the first route linking `source_port_id` -> `dest_port_id`.
    pub fn find_route(&self, source_port_id: &str, dest_port_id: &str) -> Option<&RouteRule> {
        self.routes
            .iter()
            .find(|r| r.source_port_id == source_port_id && r.dest_port_id == dest_port_id)
    }

    /// Mutable lookup of a route by ID.
    pub fn get_route_mut(&mut self, route_id: &str) -> Option<&mut RouteRule> {
        self.routes.iter_mut().find(|r| r.id == route_id)
    }

    /// Toggles a cell in the N×M Patchbay Matrix:
    /// - If no route exists between `src` and `dst`, creates and enables one (with interface-aware pacing) and returns its ID.
    /// - If an existing route is present, flips its `enabled` flag and returns its ID.
    pub fn toggle_matrix_cell(&mut self, source_port_id: &str, dest_port_id: &str) -> String {
        if let Some(existing) = self
            .routes
            .iter_mut()
            .find(|r| r.source_port_id == source_port_id && r.dest_port_id == dest_port_id)
        {
            existing.enabled = !existing.enabled;
            return existing.id.clone();
        }

        let dest_pacing = self
            .list_outputs()
            .into_iter()
            .find(|p| p.id == dest_port_id)
            .map(|p| p.interface_family.recommended_pacing())
            .unwrap_or_default();

        let id = format!("route_{}_to_{}", source_port_id, dest_port_id);
        let name = format!("{} → {}", source_port_id, dest_port_id);
        let rule = RouteRule::new(id.clone(), name, source_port_id, dest_port_id).with_pacing(dest_pacing);
        self.routes.push(rule);
        id
    }

    /// Returns number of currently enabled routes.
    pub fn active_route_count(&self) -> usize {
        self.routes.iter().filter(|r| r.enabled).count()
    }

    /// Directly transmits raw MIDI or SysEx bytes to a specific destination port across registered transports.
    pub fn send_direct(
        &mut self,
        dest_port_id: &str,
        bytes: &[u8],
        pacing: &PacingConfig,
    ) -> Result<(), MidiError> {
        for transport in &self.transports {
            let has_port = transport
                .list_outputs()
                .map(|list| list.iter().any(|p| p.id == dest_port_id))
                .unwrap_or(false);
            if has_port {
                transport.send_paced(dest_port_id, bytes, pacing)?;
                let entry = self.telemetry.entry(dest_port_id.to_string()).or_default();
                entry.tx_messages += 1;
                if bytes.first() == Some(&0xF0) {
                    entry.sysex_bytes_tx += bytes.len() as u64;
                }
                entry.last_activity = summarize_midi(bytes);
                return Ok(());
            }
        }
        Err(MidiError::PortNotFound(dest_port_id.to_string()))
    }

    /// Evaluates an incoming MIDI message from `source_port_id` against every active route,
    /// applies filters & channel remapping, forwards to destination transports, and updates telemetry.
    ///
    /// Returns the number of destination ports that received the message.
    pub fn process_incoming(&mut self, source_port_id: &str, raw_msg: &[u8]) -> Result<usize, MidiError> {
        if raw_msg.is_empty() {
            return Ok(0);
        }

        let rx_entry = self.telemetry.entry(source_port_id.to_string()).or_default();
        rx_entry.rx_messages += 1;
        rx_entry.last_activity = summarize_midi(raw_msg);

        let deliveries: Vec<(String, Vec<u8>, PacingConfig)> = self
            .routes
            .iter()
            .filter(|r| r.enabled && r.source_port_id == source_port_id)
            .filter_map(|r| {
                r.transform_message(raw_msg)
                    .map(|payload| (r.dest_port_id.clone(), payload, r.pacing))
            })
            .collect();

        let mut delivered = 0usize;
        for (dest_id, payload, pacing) in deliveries {
            self.send_direct(&dest_id, &payload, &pacing)?;
            delivered += 1;
        }
        Ok(delivered)
    }

    /// Broadcasts MIDI All Notes Off (CC 123 = 0) across all 16 channels on every connected output port.
    pub fn send_global_panic(&mut self) -> usize {
        let outputs = self.list_outputs();
        let mut count = 0usize;
        for port in outputs {
            for ch in 0u8..16 {
                let msg = [0xB0 | ch, 123, 0];
                if self.send_direct(&port.id, &msg, &PacingConfig::default()).is_ok() {
                    count += 1;
                }
            }
        }
        count
    }

    /// Serializes the current routing matrix to pretty JSON.
    pub fn routes_to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(&self.routes)
    }

    /// Loads routing rules from JSON, replacing the current matrix.
    pub fn load_routes_from_json(&mut self, json: &str) -> Result<(), serde_json::Error> {
        self.routes = serde_json::from_str(json)?;
        Ok(())
    }

    /// Builds a realistic pre-wired multi-hub studio patchbay (Unitor8, mioXL, CME, ESI, MOTU, E-MU, Serial To-Host).
    pub fn demo_studio_patchbay() -> Self {
        let mut router = Self::new();
        let vt = Arc::new(VirtualTransport::demo_multi_hub_studio());
        router.register_transport(vt);

        router.add_route(
            RouteRule::new(
                "r_keys_juno",
                "Master Keys → Juno-106 / DX7",
                "in_master_kb",
                "out_unitor_1",
            )
            .with_channel_map(ChannelMap::RemapTo(1)),
        );
        router.add_route(
            RouteRule::new(
                "r_keys_analog",
                "Master Keys → Analog Bay",
                "in_master_kb",
                "out_unitor_2",
            )
            .with_channel_map(ChannelMap::RemapTo(5)),
        );
        router.add_route(
            RouteRule::new(
                "r_daw_unitor1",
                "DAW Seq → Main Synths (Clock)",
                "in_daw_seq",
                "out_unitor_1",
            )
            .with_filter(MessageFilter::with_clock_sync()),
        );
        router.add_route(
            RouteRule::new(
                "r_daw_pedals",
                "DAW Seq → Pedalboard Loop (Clock)",
                "in_daw_seq",
                "out_mioxl_pedals",
            )
            .with_channel_map(ChannelMap::RemapTo(11))
            .with_filter(MessageFilter::with_clock_sync()),
        );
        router.add_route(
            RouteRule::new(
                "r_daw_rack",
                "DAW Seq → Outboard Rack FX",
                "in_daw_seq",
                "out_esi_rack",
            )
            .with_channel_map(ChannelMap::PassAll),
        );
        router.add_route(
            RouteRule::new(
                "r_console_dm2000",
                "Console Return → DM2000",
                "in_console",
                "out_motu_console",
            )
            .with_channel_map(ChannelMap::RemapTo(16)),
        );
        router.add_route(
            RouteRule::new(
                "r_serial_mu100",
                "SC-88 Serial → Yamaha MU100 To-Host",
                "in_serial_host",
                "out_serial_host",
            )
            .with_channel_map(ChannelMap::PassAll),
        );

        router
    }
}

fn summarize_midi(bytes: &[u8]) -> String {
    match bytes.first().copied() {
        Some(0xF0) => format!("SysEx ({} B)", bytes.len()),
        Some(0xF8) => "MIDI Clock".to_string(),
        Some(0xFA) => "Start".to_string(),
        Some(0xFC) => "Stop".to_string(),
        Some(s) if (0x90..=0x9F).contains(&s) && bytes.len() >= 3 => {
            format!("Note On CH {:02} #{}", (s & 0x0F) + 1, bytes[1])
        }
        Some(s) if (0x80..=0x8F).contains(&s) && bytes.len() >= 3 => {
            format!("Note Off CH {:02} #{}", (s & 0x0F) + 1, bytes[1])
        }
        Some(s) if (0xB0..=0xBF).contains(&s) && bytes.len() >= 3 => {
            format!("CC {}={} CH {:02}", bytes[1], bytes[2], (s & 0x0F) + 1)
        }
        Some(s) if (0xC0..=0xCF).contains(&s) && bytes.len() >= 2 => {
            format!("PC {} CH {:02}", bytes[1], (s & 0x0F) + 1)
        }
        Some(s) => format!("0x{:02X} ({} B)", s, bytes.len()),
        None => String::new(),
    }
}
