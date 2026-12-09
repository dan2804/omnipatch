//! Hardware MIDI Patchbay SysEx controllers.
//!
//! Controls internal hardware routing matrices, preset recall, and panic commands on
//! classic studio multi-port patchbays (Emagic Unitor8/AMT8, MOTU MIDI Express XT/MTP AV,
//! Roland UM-880/UM-550) over standard OS MIDI ports—zero custom USB drivers required.

/// Emagic Unitor8 / AMT8 / MT4 hardware SysEx command builder (`F0 20 31 ... F7`).
pub struct EmagicUnitorSysEx;

impl EmagicUnitorSysEx {
    /// Emagic GmbH 3-byte SysEx Manufacturer ID: `0x00 0x20 0x31` (or legacy `0x20 0x31` short header).
    /// Unitor8/AMT8 uses `F0 00 20 31 <family=0x64> <unit_id> <cmd> ... F7`.
    const HEADER: [u8; 5] = [0xF0, 0x00, 0x20, 0x31, 0x64];

    /// Recalls one of the 32 standalone hardware patch memories (`0..=31`).
    pub fn recall_patch(unit_id: u8, patch_index: u8) -> Vec<u8> {
        let mut msg = Self::HEADER.to_vec();
        msg.push(unit_id & 0x07);
        msg.push(0x01); // Recall Patch command
        msg.push(patch_index & 0x1F);
        msg.push(0xF7);
        msg
    }

    /// Sends hardware Panic (All Notes Off across all 8 outputs & 16 channels on the target unit).
    pub fn all_notes_off_panic(unit_id: u8) -> Vec<u8> {
        let mut msg = Self::HEADER.to_vec();
        msg.push(unit_id & 0x07);
        msg.push(0x0E); // Panic / Reset command
        msg.push(0x00);
        msg.push(0xF7);
        msg
    }

    /// Switches the Unitor8/AMT8 between Computer Mode (`true`) and Standalone Patchbay Mode (`false`).
    pub fn set_computer_mode(unit_id: u8, computer_mode: bool) -> Vec<u8> {
        let mut msg = Self::HEADER.to_vec();
        msg.push(unit_id & 0x07);
        msg.push(0x02); // Mode select
        msg.push(if computer_mode { 0x01 } else { 0x00 });
        msg.push(0xF7);
        msg
    }

    /// Programs a hardware patchbay route from 1-based `input_port` (`1..=8`) to an 8-bit `output_mask`
    /// (bit 0 = Output 1 .. bit 7 = Output 8), encoded safely as two 7-bit nibbles.
    pub fn set_patchbay_route(unit_id: u8, input_port_1based: u8, output_mask: u8) -> Vec<u8> {
        let port_idx = input_port_1based.clamp(1, 8) - 1;
        let low_nibble = output_mask & 0x0F;
        let high_nibble = (output_mask >> 4) & 0x0F;
        let mut msg = Self::HEADER.to_vec();
        msg.push(unit_id & 0x07);
        msg.push(0x10); // Patchbay route update
        msg.push(port_idx);
        msg.push(low_nibble);
        msg.push(high_nibble);
        msg.push(0xF7);
        msg
    }
}

/// MOTU MIDI Express XT / MIDI Timepiece AV hardware SysEx command builder (`F0 00 00 3B ... F7`).
pub struct MotuExpressSysEx;

impl MotuExpressSysEx {
    /// Mark of the Unicorn Manufacturer ID (`0x00 0x00 0x3B`).
    const HEADER: [u8; 4] = [0xF0, 0x00, 0x00, 0x3B];

    /// Recalls one of the 8 front-panel hardware routing presets (`1..=8`).
    pub fn recall_preset(preset_1_to_8: u8) -> Vec<u8> {
        let preset_zero_based = preset_1_to_8.clamp(1, 8) - 1;
        let mut msg = Self::HEADER.to_vec();
        msg.push(0x00); // Device broadcast / Express XT
        msg.push(0x01); // Recall preset
        msg.push(preset_zero_based);
        msg.push(0xF7);
        msg
    }

    /// Sends MOTU hardware All Notes Off panic command.
    pub fn all_notes_off_panic() -> Vec<u8> {
        let mut msg = Self::HEADER.to_vec();
        msg.push(0x00);
        msg.push(0x7F); // Panic
        msg.push(0xF7);
        msg
    }
}

/// Roland / Edirol UM-880 & UM-550 hardware patchbay SysEx builder (`F0 41 <dev> 00 4D 12 ... <cs> F7`).
pub struct RolandUm880SysEx;

impl RolandUm880SysEx {
    /// Recalls one of the 8 hardware patchbay memories (`1..=8`) with authentic Roland 7-bit checksum.
    pub fn recall_patch(device_id: u8, patch_1_to_8: u8) -> Vec<u8> {
        let patch_idx = patch_1_to_8.clamp(1, 8) - 1;
        let payload = [0x00, 0x00, 0x00, patch_idx];
        let sum: u32 = payload.iter().map(|&b| b as u32).sum();
        let checksum = ((128 - (sum % 128)) & 0x7F) as u8;
        let mut msg = vec![0xF0, 0x41, device_id & 0x7F, 0x00, 0x4D, 0x12];
        msg.extend_from_slice(&payload);
        msg.push(checksum);
        msg.push(0xF7);
        msg
    }
}
