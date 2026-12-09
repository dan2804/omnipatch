use serde::{Deserialize, Serialize};

/// Supported RS-232 / RS-422 serial MIDI hardware framing protocols.
///
/// Allows OmniPatch to communicate directly with classic serial MIDI interfaces and
/// Roland/Yamaha "To-Host" sound modules over standard FTDI RS-232/RS-422 USB-serial adapters
/// with zero OS kernel drivers required.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SerialProtocol {
    /// Raw hardware DIN MIDI framing at 31,250 baud 8N1 (Arduino, RPi UART, FTDI custom baud).
    RawMidi31250,
    /// Roland SC-55mkII / SC-88 / JV-1010 & Yamaha MU80 / MU100 / CS1x "To-Host" (CBX) at 38,400 baud.
    /// Uses `0xF5 <port>` (1-based) to select multi-port Parts A/B on dual-port tone generators.
    ToHost38400,
    /// Emagic Unitor8 MkI / AMT8 / MT4 RS-232 / RS-422 serial mode (115,200 or 230,400 baud).
    /// Multiplexes up to 8 daisy-chained units (64 ports) using `0xF5 <port>` prefixing.
    EmagicUnitorSerial,
    /// MOTU MIDI Timepiece II / AV serial framing (38,400 / 115,200 baud) with `0xF5 <port>` framing.
    MotuSerial,
}

impl SerialProtocol {
    /// Default serial baud rate for this protocol.
    pub fn default_baud_rate(&self) -> u32 {
        match self {
            Self::RawMidi31250 => 31_250,
            Self::ToHost38400 => 38_400,
            Self::EmagicUnitorSerial => 115_200,
            Self::MotuSerial => 115_200,
        }
    }

    /// True if this protocol multiplexes multiple logical MIDI ports via `0xF5 <port>`.
    pub fn uses_port_prefix(&self) -> bool {
        !matches!(self, Self::RawMidi31250)
    }

    /// Maximum logical MIDI ports addressable on a single serial link.
    pub fn max_ports(&self) -> u8 {
        match self {
            Self::RawMidi31250 => 1,
            Self::ToHost38400 => 2,
            Self::EmagicUnitorSerial => 64, // Up to 8 daisy-chained Unitor8/AMT8 units
            Self::MotuSerial => 8,
        }
    }
}

/// Configuration for a serial MIDI hardware link (e.g. `/dev/ttyUSB0` or `COM3`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SerialMidiConfig {
    pub device_path: String,
    pub protocol: SerialProtocol,
    pub baud_rate: u32,
    pub logical_ports: u8,
}

impl SerialMidiConfig {
    pub fn new(device_path: impl Into<String>, protocol: SerialProtocol) -> Self {
        let logical_ports = match protocol {
            SerialProtocol::RawMidi31250 => 1,
            SerialProtocol::ToHost38400 => 2,
            SerialProtocol::EmagicUnitorSerial => 8,
            SerialProtocol::MotuSerial => 8,
        };
        Self {
            device_path: device_path.into(),
            protocol,
            baud_rate: protocol.default_baud_rate(),
            logical_ports,
        }
    }
}

/// Pure-Rust stateful encoder/decoder for multiplexed RS-232/RS-422 serial MIDI byte streams.
#[derive(Debug, Clone)]
pub struct SerialFramingCodec {
    protocol: SerialProtocol,
    active_tx_port: Option<u8>,
    active_rx_port: u8,
    pending_port_select: bool,
    rx_buf: Vec<u8>,
    in_sysex: bool,
    expected_len: usize,
}

impl SerialFramingCodec {
    pub fn new(protocol: SerialProtocol) -> Self {
        Self {
            protocol,
            active_tx_port: None,
            active_rx_port: 1,
            pending_port_select: false,
            rx_buf: Vec::new(),
            in_sysex: false,
            expected_len: 0,
        }
    }

    /// Encodes a standard MIDI or SysEx message for a 1-based logical port on this serial link.
    ///
    /// For `ToHost38400`, `EmagicUnitorSerial`, and `MotuSerial`, emits `0xF5 <port>` whenever
    /// the target port changes (avoiding redundant prefix bytes on consecutive messages).
    pub fn encode_for_port(&mut self, target_port_1based: u8, midi_bytes: &[u8]) -> Vec<u8> {
        if midi_bytes.is_empty() {
            return Vec::new();
        }
        let port = target_port_1based.clamp(1, self.protocol.max_ports());
        let mut out = Vec::with_capacity(midi_bytes.len() + 2);

        if self.protocol.uses_port_prefix() && self.active_tx_port != Some(port) {
            out.push(0xF5);
            out.push(port);
            self.active_tx_port = Some(port);
        }

        out.extend_from_slice(midi_bytes);
        out
    }

    /// Feeds raw bytes received from the serial UART and returns complete `(port_1based, midi_msg)` packets.
    pub fn decode_stream(&mut self, raw_bytes: &[u8]) -> Vec<(u8, Vec<u8>)> {
        let mut messages = Vec::new();

        for &b in raw_bytes {
            // Single-byte System Real-Time messages (Clock 0xF8, Start 0xFA, Continue 0xFB, Stop 0xFC, Active Sensing 0xFE, Reset 0xFF)
            if b >= 0xF8 {
                messages.push((self.active_rx_port, vec![b]));
                continue;
            }

            // Port-select payload byte following 0xF5
            if self.pending_port_select {
                self.active_rx_port = b.clamp(1, self.protocol.max_ports());
                self.pending_port_select = false;
                continue;
            }

            // Multiplexed serial port selector (0xF5 <port>)
            if b == 0xF5 && self.protocol.uses_port_prefix() {
                self.pending_port_select = true;
                continue;
            }

            // SysEx Start
            if b == 0xF0 {
                self.rx_buf.clear();
                self.rx_buf.push(b);
                self.in_sysex = true;
                self.expected_len = 0;
                continue;
            }

            // SysEx End
            if b == 0xF7 {
                if self.in_sysex {
                    self.rx_buf.push(b);
                    messages.push((self.active_rx_port, std::mem::take(&mut self.rx_buf)));
                    self.in_sysex = false;
                }
                continue;
            }

            if self.in_sysex {
                self.rx_buf.push(b);
                continue;
            }

            // Channel Voice & System Common status bytes
            if b >= 0x80 {
                self.rx_buf.clear();
                self.rx_buf.push(b);
                self.expected_len = status_byte_length(b);
                if self.expected_len == 1 {
                    messages.push((self.active_rx_port, std::mem::take(&mut self.rx_buf)));
                    self.expected_len = 0;
                }
            } else if self.expected_len > 0 {
                self.rx_buf.push(b);
                if self.rx_buf.len() >= self.expected_len {
                    messages.push((self.active_rx_port, std::mem::take(&mut self.rx_buf)));
                    self.expected_len = 0;
                }
            }
        }

        messages
    }
}

fn status_byte_length(status: u8) -> usize {
    match status & 0xF0 {
        0x80 | 0x90 | 0xA0 | 0xB0 | 0xE0 => 3,
        0xC0 | 0xD0 => 2,
        0xF0 => match status {
            0xF1 | 0xF3 => 2,
            0xF2 => 3,
            0xF6 => 1,
            _ => 0,
        },
        _ => 0,
    }
}
