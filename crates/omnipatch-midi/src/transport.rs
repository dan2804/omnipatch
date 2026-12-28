use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use omnipatch_core::throttle::PacingConfig;
use serde::{Deserialize, Serialize};

use crate::MidiError;

/// Underlying physical or virtual MIDI transport backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransportKind {
    /// Standard OS MIDI API (`midir`: ALSA / CoreMIDI / WinMM)
    OsNative,
    /// RS-232 / RS-422 serial MIDI (Unitor8 MkI, Roland/Yamaha To-Host, raw 31,250 baud UART)
    SerialMidi,
    /// RFC 6295 RTP-MIDI over Ethernet (iConnectivity mioXL/mioXM, macOS Network MIDI)
    RtpMidi,
    /// Userspace direct USB bulk transport for orphaned legacy hubs (Midex 8, Digidesign MIDI I/O)
    LegacyUsb,
    /// In-memory virtual loopback transport for offline studio design & testing
    Virtual,
}

impl TransportKind {
    pub fn short_badge(&self) -> &'static str {
        match self {
            Self::OsNative => "USB",
            Self::SerialMidi => "SERIAL",
            Self::RtpMidi => "RTP",
            Self::LegacyUsb => "LEGACY USB",
            Self::Virtual => "VIRTUAL",
        }
    }
}

/// Direction of a MIDI port.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortDirection {
    Input,
    Output,
}

/// Auto-detected multi-port hardware MIDI hub/interface family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HardwareInterfaceFamily {
    EmagicUnitor,
    MotuExpress,
    SteinbergMidex,
    DigidesignMidiIo,
    IConnectivity,
    CmePro,
    EsiAudio,
    EmuSystems,
    RolandEdirol,
    SerialToHost,
    ClassCompliantGeneric,
}

impl HardwareInterfaceFamily {
    /// Classifies an interface family from its OS port name or serial device path.
    pub fn detect(port_name: &str) -> Self {
        let lower = port_name.to_lowercase();
        if lower.contains("unitor") || lower.contains("amt8") || lower.contains("amt-8") || lower.contains("emagic") || lower.contains("mt4") {
            Self::EmagicUnitor
        } else if lower.contains("motu") || lower.contains("midi express") || lower.contains("mtp") || lower.contains("timepiece") {
            Self::MotuExpress
        } else if lower.contains("midex") || lower.contains("steinberg") {
            Self::SteinbergMidex
        } else if lower.contains("digidesign") || lower.contains("midi i/o") || lower.contains("midi io") {
            Self::DigidesignMidiIo
        } else if lower.contains("mioxl") || lower.contains("mioxm") || lower.contains("mio10") || lower.contains("mio4") || lower.contains("mio2") || lower.contains("iconnect") {
            Self::IConnectivity
        } else if lower.contains("u6midi") || lower.contains("h4midi") || lower.contains("widi") || lower.contains("cme") {
            Self::CmePro
        } else if lower.contains("m8u") || lower.contains("m4u") || lower.contains("midimate") || lower.contains("esi ") {
            Self::EsiAudio
        } else if lower.contains("xmidi") || lower.contains("e-mu") || lower.contains("emu ") {
            Self::EmuSystems
        } else if lower.contains("to-host") || lower.contains("to host") || lower.contains("cbx") || lower.contains("ttyusb") || lower.contains("ttys") || lower.starts_with("com") {
            Self::SerialToHost
        } else if lower.contains("um-880") || lower.contains("um-550") || lower.contains("um-one") || lower.contains("um-3") || lower.contains("edirol") || lower.contains("roland") {
            Self::RolandEdirol
        } else {
            Self::ClassCompliantGeneric
        }
    }

    pub fn display_badge(&self) -> &'static str {
        match self {
            Self::EmagicUnitor => "UNITOR/AMT8",
            Self::MotuExpress => "MOTU",
            Self::SteinbergMidex => "MIDEX",
            Self::DigidesignMidiIo => "MIDI I/O",
            Self::IConnectivity => "ICONNECTIVITY",
            Self::CmePro => "CME",
            Self::EsiAudio => "ESI",
            Self::EmuSystems => "E-MU",
            Self::RolandEdirol => "ROLAND UM",
            Self::SerialToHost => "TO-HOST",
            Self::ClassCompliantGeneric => "CLASS-MIDI",
        }
    }

    /// Returns hardware-safe default SysEx pacing tailored to known interface firmware quirks.
    pub fn recommended_pacing(&self) -> PacingConfig {
        match self {
            // Early E-MU Xmidi USB interfaces can drop long back-to-back SysEx frames without small gaps
            Self::EmuSystems => PacingConfig {
                inter_byte_delay_ms: 1,
                inter_message_delay_ms: 30,
                chunk_size_bytes: 32,
            },
            // Serial interfaces at 31.25k/38.4k benefit from modest SysEx packet spacing
            Self::SerialToHost => PacingConfig {
                inter_byte_delay_ms: 0,
                inter_message_delay_ms: 25,
                chunk_size_bytes: 64,
            },
            _ => PacingConfig::default(),
        }
    }

    /// True if this interface family supports hardware patchbay routing/preset recall via SysEx.
    pub fn supports_hardware_patchbay_sysex(&self) -> bool {
        matches!(
            self,
            Self::EmagicUnitor | Self::MotuExpress | Self::RolandEdirol | Self::IConnectivity | Self::CmePro
        )
    }
}

/// Stable descriptor for any discovered MIDI port across all transports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MidiPortDescriptor {
    pub id: String,
    pub name: String,
    pub direction: PortDirection,
    pub transport: TransportKind,
    pub interface_family: HardwareInterfaceFamily,
    pub port_index: usize,
    pub connected: bool,
}

impl MidiPortDescriptor {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        direction: PortDirection,
        transport: TransportKind,
        port_index: usize,
    ) -> Self {
        let name_str = name.into();
        let family = HardwareInterfaceFamily::detect(&name_str);
        Self {
            id: id.into(),
            name: name_str,
            direction,
            transport,
            interface_family: family,
            port_index,
            connected: true,
        }
    }
}

/// Unified pluggable MIDI transport backend (OS MIDI, Serial, RTP-MIDI, Legacy USB, or Virtual).
pub trait MidiTransport: Send + Sync {
    fn kind(&self) -> TransportKind;
    fn list_inputs(&self) -> Result<Vec<MidiPortDescriptor>, MidiError>;
    fn list_outputs(&self) -> Result<Vec<MidiPortDescriptor>, MidiError>;
    fn send(&self, port_id: &str, data: &[u8]) -> Result<(), MidiError>;

    /// Opens a persistent listener on the specified input port so incoming hardware MIDI/SysEx
    /// messages are buffered for lock-free UI polling via [`Self::drain_incoming`].
    fn open_input(&self, _port_id: &str) -> Result<(), MidiError> {
        Ok(())
    }

    /// Drains all buffered incoming raw MIDI/SysEx packets received from `port_id` since the last poll.
    fn drain_incoming(&self, _port_id: &str) -> Vec<Vec<u8>> {
        Vec::new()
    }

    /// Sends a MIDI/SysEx payload respecting per-device pacing constraints.
    fn send_paced(&self, port_id: &str, data: &[u8], pacing: &PacingConfig) -> Result<(), MidiError> {
        let is_sysex = data.first() == Some(&0xF0);
        if !is_sysex || (pacing.inter_byte_delay_ms == 0 && pacing.chunk_size_bytes == 0) {
            return self.send(port_id, data);
        }

        if pacing.chunk_size_bytes > 0 && data.len() > pacing.chunk_size_bytes {
            for chunk in data.chunks(pacing.chunk_size_bytes) {
                self.send(port_id, chunk)?;
                if pacing.inter_message_delay_ms > 0 {
                    thread::sleep(Duration::from_millis(pacing.inter_message_delay_ms));
                }
            }
            return Ok(());
        }

        if pacing.inter_byte_delay_ms > 0 {
            for &b in data {
                self.send(port_id, &[b])?;
                thread::sleep(Duration::from_millis(pacing.inter_byte_delay_ms));
            }
            return Ok(());
        }

        self.send(port_id, data)
    }
}

/// In-memory virtual multi-port transport for offline studio patching, simulation, and tests.
#[derive(Default, Clone)]
pub struct VirtualTransport {
    inputs: Arc<Mutex<Vec<MidiPortDescriptor>>>,
    outputs: Arc<Mutex<Vec<MidiPortDescriptor>>>,
    sent_log: Arc<Mutex<HashMap<String, Vec<Vec<u8>>>>>,
    rx_queues: Arc<Mutex<HashMap<String, Vec<Vec<u8>>>>>,
}

impl VirtualTransport {
    pub fn new() -> Self {
        Self::default()
    }

    /// Enqueues a simulated incoming MIDI/SysEx packet onto a virtual input port (for loopback / tests).
    pub fn inject_incoming(&self, port_id: &str, data: &[u8]) {
        self.rx_queues
            .lock()
            .expect("VirtualTransport rx_queues poisoned")
            .entry(port_id.to_string())
            .or_default()
            .push(data.to_vec());
    }

    pub fn add_input(&self, id: &str, name: &str, transport: TransportKind) -> MidiPortDescriptor {
        let mut inputs = self.inputs.lock().expect("VirtualTransport inputs poisoned");
        let desc = MidiPortDescriptor::new(id, name, PortDirection::Input, transport, inputs.len());
        inputs.push(desc.clone());
        desc
    }

    pub fn add_output(&self, id: &str, name: &str, transport: TransportKind) -> MidiPortDescriptor {
        let mut outputs = self.outputs.lock().expect("VirtualTransport outputs poisoned");
        let desc = MidiPortDescriptor::new(id, name, PortDirection::Output, transport, outputs.len());
        outputs.push(desc.clone());
        desc
    }

    /// Returns all raw MIDI packets sent to a given virtual output port ID.
    pub fn sent_packets(&self, port_id: &str) -> Vec<Vec<u8>> {
        self.sent_log
            .lock()
            .expect("VirtualTransport sent_log poisoned")
            .get(port_id)
            .cloned()
            .unwrap_or_default()
    }

    /// Clears recorded output packets.
    pub fn clear_sent(&self) {
        self.sent_log
            .lock()
            .expect("VirtualTransport sent_log poisoned")
            .clear();
    }

    /// Populates a realistic multi-hub studio topology (Unitor8, mioXL, CME, ESI, E-MU, Serial To-Host).
    pub fn demo_multi_hub_studio() -> Self {
        let vt = Self::new();
        // Inputs
        vt.add_input("in_master_kb", "CME U6MIDI Pro Port 1 (Master Keys)", TransportKind::OsNative);
        vt.add_input("in_daw_seq", "iConnectivity mioXL DIN 1 (DAW Seq)", TransportKind::OsNative);
        vt.add_input("in_unitor_1", "Emagic Unitor8 Port 1 (Synth Return)", TransportKind::OsNative);
        vt.add_input("in_console", "MOTU MIDI Express XT Port 8 (Console)", TransportKind::OsNative);
        vt.add_input("in_serial_host", "Roland SC-88 To-Host (/dev/ttyUSB0)", TransportKind::SerialMidi);

        // Outputs
        vt.add_output("out_unitor_1", "Emagic Unitor8 Port 1 (Juno-106 / DX7)", TransportKind::OsNative);
        vt.add_output("out_unitor_2", "Emagic Unitor8 Port 2 (Analog Bay)", TransportKind::OsNative);
        vt.add_output("out_mioxl_pedals", "iConnectivity mioXL Port 3 (Pedalboard)", TransportKind::OsNative);
        vt.add_output("out_esi_rack", "ESI M8U eX Port 4 (Outboard Rack FX)", TransportKind::OsNative);
        vt.add_output("out_motu_console", "MOTU MIDI Express XT Port 8 (DM2000)", TransportKind::OsNative);
        vt.add_output("out_emu_legacy", "E-MU Xmidi 2x2 Port 1 (Vintage Synth)", TransportKind::OsNative);
        vt.add_output("out_serial_host", "Yamaha MU100 To-Host (/dev/ttyUSB0)", TransportKind::SerialMidi);
        vt
    }
}

impl MidiTransport for VirtualTransport {
    fn kind(&self) -> TransportKind {
        TransportKind::Virtual
    }

    fn list_inputs(&self) -> Result<Vec<MidiPortDescriptor>, MidiError> {
        Ok(self.inputs.lock().expect("VirtualTransport inputs poisoned").clone())
    }

    fn list_outputs(&self) -> Result<Vec<MidiPortDescriptor>, MidiError> {
        Ok(self.outputs.lock().expect("VirtualTransport outputs poisoned").clone())
    }

    fn send(&self, port_id: &str, data: &[u8]) -> Result<(), MidiError> {
        let exists = self
            .outputs
            .lock()
            .expect("VirtualTransport outputs poisoned")
            .iter()
            .any(|p| p.id == port_id);
        if !exists {
            return Err(MidiError::PortNotFound(port_id.to_string()));
        }
        self.sent_log
            .lock()
            .expect("VirtualTransport sent_log poisoned")
            .entry(port_id.to_string())
            .or_default()
            .push(data.to_vec());
        Ok(())
    }

    fn drain_incoming(&self, port_id: &str) -> Vec<Vec<u8>> {
        self.rx_queues
            .lock()
            .expect("VirtualTransport rx_queues poisoned")
            .remove(port_id)
            .unwrap_or_default()
    }
}

/// Persistent native OS MIDI transport backed by `midir` (ALSA / CoreMIDI / WinMM).
///
/// Keeps output & input connections open in a cache so real-time MIDI notes, CC sweeps, and SysEx
/// packets never incur per-message port open/close latency.
#[cfg(feature = "native-midi")]
pub struct OsMidiTransport {
    client_name: String,
    open_outputs: Mutex<HashMap<String, midir::MidiOutputConnection>>,
    open_inputs: Mutex<HashMap<String, midir::MidiInputConnection<()>>>,
    rx_queues: Arc<Mutex<HashMap<String, Vec<Vec<u8>>>>>,
}

#[cfg(feature = "native-midi")]
impl OsMidiTransport {
    pub fn new(client_name: impl Into<String>) -> Self {
        Self {
            client_name: client_name.into(),
            open_outputs: Mutex::new(HashMap::new()),
            open_inputs: Mutex::new(HashMap::new()),
            rx_queues: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Drops cached port handles so hot-plugged USB hubs are re-bound cleanly on next send/open.
    pub fn rescan(&self) {
        if let Ok(mut guard) = self.open_outputs.lock() {
            guard.clear();
        }
        if let Ok(mut guard) = self.open_inputs.lock() {
            guard.clear();
        }
    }

    fn make_port_id(direction: PortDirection, idx: usize, name: &str) -> String {
        let dir = match direction {
            PortDirection::Input => "in",
            PortDirection::Output => "out",
        };
        let slug: String = name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
            .collect();
        format!("os_{}_{}_{}", dir, idx, slug)
    }
}

#[cfg(feature = "native-midi")]
impl MidiTransport for OsMidiTransport {
    fn kind(&self) -> TransportKind {
        TransportKind::OsNative
    }

    fn list_inputs(&self) -> Result<Vec<MidiPortDescriptor>, MidiError> {
        let midi_in = midir::MidiInput::new(&self.client_name)
            .map_err(|e| MidiError::InitError(e.to_string()))?;
        let mut list = Vec::new();
        for (i, p) in midi_in.ports().iter().enumerate() {
            let name = midi_in.port_name(p).unwrap_or_else(|_| format!("MIDI Input {}", i));
            let id = Self::make_port_id(PortDirection::Input, i, &name);
            list.push(MidiPortDescriptor::new(id, name, PortDirection::Input, TransportKind::OsNative, i));
        }
        Ok(list)
    }

    fn list_outputs(&self) -> Result<Vec<MidiPortDescriptor>, MidiError> {
        let midi_out = midir::MidiOutput::new(&self.client_name)
            .map_err(|e| MidiError::InitError(e.to_string()))?;
        let mut list = Vec::new();
        for (i, p) in midi_out.ports().iter().enumerate() {
            let name = midi_out.port_name(p).unwrap_or_else(|_| format!("MIDI Output {}", i));
            let id = Self::make_port_id(PortDirection::Output, i, &name);
            list.push(MidiPortDescriptor::new(id, name, PortDirection::Output, TransportKind::OsNative, i));
        }
        Ok(list)
    }

    fn send(&self, port_id: &str, data: &[u8]) -> Result<(), MidiError> {
        let mut cache = self
            .open_outputs
            .lock()
            .map_err(|_| MidiError::ConnectionError("Output cache lock poisoned".into()))?;

        if let Some(conn) = cache.get_mut(port_id) {
            return conn.send(data).map_err(|e| MidiError::SendError(e.to_string()));
        }

        let midi_out = midir::MidiOutput::new(&self.client_name)
            .map_err(|e| MidiError::InitError(e.to_string()))?;
        let ports = midi_out.ports();
        let target = ports
            .iter()
            .enumerate()
            .find(|(i, p)| {
                let name = midi_out.port_name(p).unwrap_or_else(|_| format!("MIDI Output {}", i));
                Self::make_port_id(PortDirection::Output, *i, &name) == port_id
            })
            .map(|(_, p)| p)
            .ok_or_else(|| MidiError::PortNotFound(port_id.to_string()))?;

        let mut conn = midi_out
            .connect(target, &self.client_name)
            .map_err(|e| MidiError::ConnectionError(e.to_string()))?;
        conn.send(data).map_err(|e| MidiError::SendError(e.to_string()))?;
        cache.insert(port_id.to_string(), conn);
        Ok(())
    }

    fn open_input(&self, port_id: &str) -> Result<(), MidiError> {
        let mut cache = self
            .open_inputs
            .lock()
            .map_err(|_| MidiError::ConnectionError("Input cache lock poisoned".into()))?;
        if cache.contains_key(port_id) {
            return Ok(());
        }

        let midi_in = midir::MidiInput::new(&self.client_name)
            .map_err(|e| MidiError::InitError(e.to_string()))?;
        let ports = midi_in.ports();
        let target = ports
            .iter()
            .enumerate()
            .find(|(i, p)| {
                let name = midi_in.port_name(p).unwrap_or_else(|_| format!("MIDI Input {}", i));
                Self::make_port_id(PortDirection::Input, *i, &name) == port_id
            })
            .map(|(_, p)| p)
            .ok_or_else(|| MidiError::PortNotFound(port_id.to_string()))?;

        let rx_queues = Arc::clone(&self.rx_queues);
        let key = port_id.to_string();
        let conn = midi_in
            .connect(
                target,
                &self.client_name,
                move |_stamp, message, _| {
                    if let Ok(mut map) = rx_queues.lock() {
                        let q = map.entry(key.clone()).or_default();
                        if q.len() < 1024 {
                            q.push(message.to_vec());
                        }
                    }
                },
                (),
            )
            .map_err(|e| MidiError::ConnectionError(e.to_string()))?;
        cache.insert(port_id.to_string(), conn);
        Ok(())
    }

    fn drain_incoming(&self, port_id: &str) -> Vec<Vec<u8>> {
        self.rx_queues
            .lock()
            .ok()
            .and_then(|mut map| map.remove(port_id))
            .unwrap_or_default()
    }
}
