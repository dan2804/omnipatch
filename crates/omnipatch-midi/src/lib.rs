pub mod patchbay_sysex;
pub mod router;
pub mod serial;
pub mod transport;

pub use patchbay_sysex::{EmagicUnitorSysEx, MotuExpressSysEx, RolandUm880SysEx};
pub use router::{ChannelMap, MessageFilter, MidiRouter, PortTelemetry, RouteRule};
pub use serial::{SerialFramingCodec, SerialMidiConfig, SerialProtocol};
#[cfg(feature = "native-midi")]
pub use transport::OsMidiTransport;
pub use transport::{
    HardwareInterfaceFamily, MidiPortDescriptor, MidiTransport, PortDirection, TransportKind,
    VirtualTransport,
};

use omnipatch_core::throttle::PacingConfig;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum MidiError {
    #[error("MIDI init error: {0}")]
    InitError(String),
    #[error("MIDI port not found: {0}")]
    PortNotFound(String),
    #[error("MIDI connection error: {0}")]
    ConnectionError(String),
    #[error("MIDI send error: {0}")]
    SendError(String),
}

pub struct MidiManager {
    #[allow(dead_code)]
    client_name: String,
}

impl MidiManager {
    pub fn new(client_name: &str) -> Self {
        Self {
            client_name: client_name.to_string(),
        }
    }

    #[cfg(feature = "native-midi")]
    pub fn list_output_ports(&self) -> Result<Vec<(usize, String)>, MidiError> {
        let midi_out = midir::MidiOutput::new(&self.client_name)
            .map_err(|e| MidiError::InitError(e.to_string()))?;
        let ports = midi_out.ports();
        let mut list = Vec::new();
        for (i, p) in ports.iter().enumerate() {
            let name = midi_out.port_name(p).unwrap_or_else(|_| format!("Port {}", i));
            list.push((i, name));
        }
        Ok(list)
    }

    #[cfg(not(feature = "native-midi"))]
    pub fn list_output_ports(&self) -> Result<Vec<(usize, String)>, MidiError> {
        Ok(vec![
            (0, "OmniPatch Virtual Output Loopback 1".to_string()),
            (1, "OmniPatch USB-MIDI Interface 2".to_string()),
        ])
    }

    #[cfg(feature = "native-midi")]
    pub fn list_input_ports(&self) -> Result<Vec<(usize, String)>, MidiError> {
        let midi_in = midir::MidiInput::new(&self.client_name)
            .map_err(|e| MidiError::InitError(e.to_string()))?;
        let ports = midi_in.ports();
        let mut list = Vec::new();
        for (i, p) in ports.iter().enumerate() {
            let name = midi_in.port_name(p).unwrap_or_else(|_| format!("Port {}", i));
            list.push((i, name));
        }
        Ok(list)
    }

    #[cfg(not(feature = "native-midi"))]
    pub fn list_input_ports(&self) -> Result<Vec<(usize, String)>, MidiError> {
        Ok(vec![(0, "OmniPatch Virtual Input Loopback 1".to_string())])
    }

    /// Transmit raw byte packet to destination MIDI port
    #[cfg(feature = "native-midi")]
    pub fn send_raw(&self, port_index: usize, data: &[u8]) -> Result<(), MidiError> {
        let midi_out = midir::MidiOutput::new(&self.client_name)
            .map_err(|e| MidiError::InitError(e.to_string()))?;
        let ports = midi_out.ports();
        let port = ports
            .get(port_index)
            .ok_or_else(|| MidiError::PortNotFound(format!("Output port index {}", port_index)))?;
        let mut conn = midi_out
            .connect(port, &self.client_name)
            .map_err(|e| MidiError::ConnectionError(e.to_string()))?;
        conn.send(data)
            .map_err(|e| MidiError::SendError(e.to_string()))?;
        Ok(())
    }

    /// Transmit raw byte packet in virtual/non-native mode
    #[cfg(not(feature = "native-midi"))]
    pub fn send_raw(&self, _port_index: usize, _data: &[u8]) -> Result<(), MidiError> {
        Ok(())
    }
}

#[derive(Default)]
pub struct VirtualMidiOutput {
    pub sent_messages: Vec<Vec<u8>>,
}

impl VirtualMidiOutput {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn send(&mut self, bytes: &[u8]) -> Result<(), MidiError> {
        self.sent_messages.push(bytes.to_vec());
        Ok(())
    }
}

/// Helper to simulate or send throttled SysEx stream
pub fn send_sysex_throttled_virtual(
    out: &mut VirtualMidiOutput,
    bytes: &[u8],
    pacing: &PacingConfig,
) -> Result<(), MidiError> {
    if pacing.inter_byte_delay_ms == 0 {
        out.send(bytes)?;
    } else {
        for &b in bytes {
            out.send(&[b])?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn test_hardware_interface_family_detection_and_pacing() {
        assert_eq!(
            HardwareInterfaceFamily::detect("Emagic Unitor8 Port 1"),
            HardwareInterfaceFamily::EmagicUnitor
        );
        assert_eq!(
            HardwareInterfaceFamily::detect("AMT8 Port 4"),
            HardwareInterfaceFamily::EmagicUnitor
        );
        assert_eq!(
            HardwareInterfaceFamily::detect("MOTU MIDI Express XT Port 2"),
            HardwareInterfaceFamily::MotuExpress
        );
        assert_eq!(
            HardwareInterfaceFamily::detect("Steinberg Midex 8 Port 3"),
            HardwareInterfaceFamily::SteinbergMidex
        );
        assert_eq!(
            HardwareInterfaceFamily::detect("Digidesign MIDI I/O Port 10"),
            HardwareInterfaceFamily::DigidesignMidiIo
        );
        assert_eq!(
            HardwareInterfaceFamily::detect("iConnectivity mioXL DIN 1"),
            HardwareInterfaceFamily::IConnectivity
        );
        assert_eq!(
            HardwareInterfaceFamily::detect("CME U6MIDI Pro Port 1"),
            HardwareInterfaceFamily::CmePro
        );
        assert_eq!(
            HardwareInterfaceFamily::detect("ESI M8U eX Port 12"),
            HardwareInterfaceFamily::EsiAudio
        );
        assert_eq!(
            HardwareInterfaceFamily::detect("E-MU Xmidi 2x2 Port 1"),
            HardwareInterfaceFamily::EmuSystems
        );
        assert_eq!(
            HardwareInterfaceFamily::detect("Roland UM-880 Port 8"),
            HardwareInterfaceFamily::RolandEdirol
        );
        assert_eq!(
            HardwareInterfaceFamily::detect("Yamaha MU100 To-Host (/dev/ttyUSB0)"),
            HardwareInterfaceFamily::SerialToHost
        );

        // E-MU Xmidi automatically receives hardware-safe SysEx chunk pacing
        let emu_pacing = HardwareInterfaceFamily::EmuSystems.recommended_pacing();
        assert!(emu_pacing.inter_byte_delay_ms > 0);
        assert!(emu_pacing.chunk_size_bytes > 0);
    }

    #[test]
    fn test_serial_midi_multiplexing_and_demux_roundtrip() {
        // 1. Emagic Unitor8 RS-232/RS-422 serial port multiplexing (0xF5 <port>)
        let mut tx = SerialFramingCodec::new(SerialProtocol::EmagicUnitorSerial);
        let mut wire = Vec::new();
        wire.extend(tx.encode_for_port(1, &[0x90, 60, 100])); // Note On on Port 1
        wire.extend(tx.encode_for_port(1, &[0x80, 60, 0])); // Same port: no duplicate F5
        wire.extend(tx.encode_for_port(4, &[0xF0, 0x41, 0x32, 0x00, 0xF7])); // SysEx on Port 4
        wire.push(0xF8); // Interleaved Real-Time MIDI Clock

        // Verify redundant F5 was suppressed on consecutive Port 1 messages
        assert_eq!(&wire[0..2], &[0xF5, 0x01]);
        assert_eq!(&wire[2..5], &[0x90, 60, 100]);
        assert_eq!(&wire[5..8], &[0x80, 60, 0]);
        assert_eq!(&wire[8..10], &[0xF5, 0x04]);

        let mut rx = SerialFramingCodec::new(SerialProtocol::EmagicUnitorSerial);
        let decoded = rx.decode_stream(&wire);
        assert_eq!(decoded.len(), 4);
        assert_eq!(decoded[0], (1, vec![0x90, 60, 100]));
        assert_eq!(decoded[1], (1, vec![0x80, 60, 0]));
        assert_eq!(decoded[2], (4, vec![0xF0, 0x41, 0x32, 0x00, 0xF7]));
        assert_eq!(decoded[3], (4, vec![0xF8]));

        // 2. Raw 31,250 baud DIN MIDI emits no F5 prefix
        let mut raw_tx = SerialFramingCodec::new(SerialProtocol::RawMidi31250);
        assert_eq!(raw_tx.encode_for_port(1, &[0xB0, 74, 96]), vec![0xB0, 74, 96]);
    }

    #[test]
    fn test_hardware_patchbay_sysex_builders() {
        let u_patch = EmagicUnitorSysEx::recall_patch(0, 5);
        assert_eq!(u_patch, vec![0xF0, 0x00, 0x20, 0x31, 0x64, 0x00, 0x01, 0x05, 0xF7]);

        let u_route = EmagicUnitorSysEx::set_patchbay_route(0, 1, 0b1010_0101);
        assert_eq!(u_route, vec![0xF0, 0x00, 0x20, 0x31, 0x64, 0x00, 0x10, 0x00, 0x05, 0x0A, 0xF7]);

        let motu = MotuExpressSysEx::recall_preset(3);
        assert_eq!(motu, vec![0xF0, 0x00, 0x00, 0x3B, 0x00, 0x01, 0x02, 0xF7]);

        let um880 = RolandUm880SysEx::recall_patch(0x10, 2);
        assert_eq!(um880.first(), Some(&0xF0));
        assert_eq!(um880.last(), Some(&0xF7));
        // Roland checksum: payload [0, 0, 0, 1] -> (128 - 1) & 0x7F = 0x7F
        assert_eq!(um880[um880.len() - 2], 0x7F);
    }

    #[test]
    fn test_midi_router_channel_remap_filters_and_persistence() {
        let vt = Arc::new(VirtualTransport::new());
        vt.add_input("in_kb", "CME U6MIDI Pro Port 1", TransportKind::OsNative);
        vt.add_output("out_juno", "Emagic Unitor8 Port 1", TransportKind::OsNative);
        vt.add_output("out_bigsky", "iConnectivity mioXL Port 3", TransportKind::OsNative);

        let mut router = MidiRouter::new();
        router.register_transport(vt.clone());

        // Route 1: Master Keys -> Juno (remap all channels to CH 1, block Clock & Active Sensing)
        router.add_route(
            RouteRule::new("r1", "Keys -> Juno", "in_kb", "out_juno")
                .with_channel_map(ChannelMap::RemapTo(1)),
        );
        // Route 2: Master Keys -> BigSky (remap CH 1..16 -> CH 11, allow Clock sync)
        router.add_route(
            RouteRule::new("r2", "Keys -> BigSky", "in_kb", "out_bigsky")
                .with_channel_map(ChannelMap::RemapTo(11))
                .with_filter(MessageFilter::with_clock_sync()),
        );

        // Send Note On on CH 4 (0x93): Juno should receive CH 1 (0x90), BigSky CH 11 (0x9A)
        let delivered = router.process_incoming("in_kb", &[0x93, 64, 110]).unwrap();
        assert_eq!(delivered, 2);
        assert_eq!(vt.sent_packets("out_juno"), vec![vec![0x90, 64, 110]]);
        assert_eq!(vt.sent_packets("out_bigsky"), vec![vec![0x9A, 64, 110]]);

        // Send MIDI Clock (0xF8): only BigSky receives it (Juno clock filter defaults off)
        let clk = router.process_incoming("in_kb", &[0xF8]).unwrap();
        assert_eq!(clk, 1);
        assert_eq!(vt.sent_packets("out_juno").len(), 1);
        assert_eq!(vt.sent_packets("out_bigsky").len(), 2);

        // Active Sensing (0xFE) blocked on both routes by default
        let fe = router.process_incoming("in_kb", &[0xFE]).unwrap();
        assert_eq!(fe, 0);

        // JSON persistence round-trip
        let json = router.routes_to_json().unwrap();
        let mut restored = MidiRouter::new();
        restored.load_routes_from_json(&json).unwrap();
        assert_eq!(restored.routes.len(), 2);
        assert_eq!(restored.routes[1].channel_map, ChannelMap::RemapTo(11));

        // Global Panic broadcasts CC 123 = 0 across 16 channels × 2 ports = 32 messages
        let panic_msgs = router.send_global_panic();
        assert_eq!(panic_msgs, 32);
    }
}
