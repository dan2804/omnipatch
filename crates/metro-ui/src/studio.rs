use serde::{Deserialize, Serialize};
use crate::icon::{SynthGlyph, SynthHardwareGraphic};
use crate::layout::{DeviceClass, MetroTile, SynthCapabilities};
use crate::theme::HardwarePaletteResolver;

/// Live MIDI connection status of a studio device
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceConnectionStatus {
    /// Actively linked and communicating with hardware edit buffer
    Online,
    /// Transmitting or receiving SysEx patch dump
    Syncing,
    /// Physical MIDI cable unplugged or device turned off
    Offline,
    /// Virtual editing mode without physical hardware attached
    Virtual,
}

impl DeviceConnectionStatus {
    pub fn badge_text(&self) -> &'static str {
        match self {
            DeviceConnectionStatus::Online => "ONLINE",
            DeviceConnectionStatus::Syncing => "SYNCING",
            DeviceConnectionStatus::Offline => "OFFLINE",
            DeviceConnectionStatus::Virtual => "VIRTUAL",
        }
    }

    pub fn color_hex(&self) -> &'static str {
        match self {
            DeviceConnectionStatus::Online => "#10b981", // Emerald Green
            DeviceConnectionStatus::Syncing => "#f59e0b", // Amber
            DeviceConnectionStatus::Offline => "#64748b", // Slate Grey
            DeviceConnectionStatus::Virtual => "#3b82f6", // Blue
        }
    }
}

/// A physical instrument configured in the user's studio
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudioDevice {
    pub id: String,
    pub manufacturer: String,
    pub model: String,
    pub user_alias: String,
    pub midi_in_port: String,
    pub midi_out_port: String,
    pub midi_channel: u8,
    pub sysex_device_id: u8,
    pub connection_status: DeviceConnectionStatus,
    pub active_patch_name: String,
    #[serde(default)]
    pub device_class: DeviceClass,
    pub graphic: SynthHardwareGraphic,
    pub glyph: SynthGlyph,
    pub capabilities: SynthCapabilities,
}

impl StudioDevice {
    pub fn new(
        id: &str,
        manufacturer: &str,
        model: &str,
        midi_in: &str,
        midi_out: &str,
        midi_channel: u8,
        sysex_device_id: u8,
    ) -> Self {
        let device_class = DeviceClass::for_model(model);
        let graphic = SynthHardwareGraphic::for_model(manufacturer, model);
        let glyph = SynthGlyph::for_model(manufacturer, model);
        let capabilities = SynthCapabilities::for_model(model);
        Self {
            id: id.to_string(),
            manufacturer: manufacturer.to_string(),
            model: model.to_string(),
            user_alias: model.to_string(),
            midi_in_port: midi_in.to_string(),
            midi_out_port: midi_out.to_string(),
            midi_channel,
            sysex_device_id,
            connection_status: DeviceConnectionStatus::Online,
            active_patch_name: "Preset 01".to_string(),
            device_class,
            graphic,
            glyph,
            capabilities,
        }
    }

    pub fn with_alias(mut self, alias: &str) -> Self {
        self.user_alias = alias.to_string();
        self
    }

    pub fn with_patch(mut self, patch: &str) -> Self {
        self.active_patch_name = patch.to_string();
        self
    }

    pub fn with_status(mut self, status: DeviceConnectionStatus) -> Self {
        self.connection_status = status;
        self
    }

    /// Converts this configured studio device into a Windows 8 Metro Live Tile
    pub fn to_tile(&self) -> MetroTile {
        let palette_info = HardwarePaletteResolver::resolve(&self.manufacturer, &self.model);
        let sub = format!(
            "Ch {} · SysEx ID {} · {}",
            self.midi_channel,
            self.sysex_device_id,
            self.connection_status.badge_text()
        );

        MetroTile::new(
            &format!("tile_{}", self.id),
            &self.user_alias,
            &palette_info.palette.col1,
            &palette_info.palette.col1_text,
        )
        .wide()
        .with_badge(&self.manufacturer.to_uppercase())
        .with_hardware_graphic(self.graphic)
        .with_glyph(self.glyph)
        .with_subtitle(&sub)
        .with_action(&format!("openEditor('{}')", self.id))
    }
}

/// Catalog entry for browsing synthesizers, pedals, rack FX, and mixers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub id: String,
    pub manufacturer: String,
    pub model: String,
    pub category: String,
    #[serde(default)]
    pub device_class: DeviceClass,
    pub preset_count: u32,
    pub default_midi_channel: u8,
    pub graphic: SynthHardwareGraphic,
    pub glyph: SynthGlyph,
}

impl CatalogEntry {
    pub fn new(manufacturer: &str, model: &str, category: &str, preset_count: u32) -> Self {
        Self {
            id: format!("{}_{}", manufacturer.to_lowercase().replace(' ', "_"), model.to_lowercase().replace([' ', '-', '/'], "_")),
            manufacturer: manufacturer.to_string(),
            model: model.to_string(),
            category: category.to_string(),
            device_class: DeviceClass::for_device(category, model),
            preset_count,
            default_midi_channel: 1,
            graphic: SynthHardwareGraphic::for_model(manufacturer, model),
            glyph: SynthGlyph::for_model(manufacturer, model),
        }
    }
}

/// The user's active studio workspace (e.g. "Main Studio Desk")
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudioWorkspace {
    pub name: String,
    pub devices: Vec<StudioDevice>,
    pub selected_device_id: Option<String>,
}

impl StudioWorkspace {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            devices: Vec::new(),
            selected_device_id: None,
        }
    }

    /// Default studio workspace pre-configured with popular instruments
    pub fn default_studio() -> Self {
        let mut ws = Self::new("Main Studio Desk");
        ws.add_device(
            StudioDevice::new("juno106", "Roland", "Juno-106", "USB MIDI 1", "USB MIDI 1", 1, 16)
                .with_alias("Juno-106")
                .with_patch("A-11 STRING ENS 1")
                .with_status(DeviceConnectionStatus::Online),
        );
        ws.add_device(
            StudioDevice::new("tr808", "Roland", "TR-808", "MIDI Thru 2", "MIDI Thru 2", 10, 1)
                .with_alias("TR-808 Rhythm")
                .with_patch("BASIC PATTERN 01 A")
                .with_status(DeviceConnectionStatus::Online),
        );
        ws.add_device(
            StudioDevice::new("dx7", "Yamaha", "DX7-II FD", "USB MIDI 1", "USB MIDI 1", 2, 32)
                .with_alias("DX7-II FD")
                .with_patch("INT 01 E.PIANO 1")
                .with_status(DeviceConnectionStatus::Online),
        );
        ws.add_device(
            StudioDevice::new("tb303", "Roland", "TB-303", "CV/Gate Conv", "CV/Gate Conv", 3, 1)
                .with_alias("TB-303 Bass Line")
                .with_patch("PATTERN 01 ACID")
                .with_status(DeviceConnectionStatus::Online),
        );
        ws.add_device(
            StudioDevice::new("sub37", "Moog", "Subsequent 37", "USB MIDI 2", "USB MIDI 2", 4, 1)
                .with_alias("Subsequent 37")
                .with_patch("01 FAT LEAD")
                .with_status(DeviceConnectionStatus::Online),
        );
        ws.add_device(
            StudioDevice::new("prophet5", "Sequential", "Prophet-5", "USB MIDI 2", "USB MIDI 2", 5, 1)
                .with_alias("Prophet-5 Rev 4")
                .with_patch("41 BRASS")
                .with_status(DeviceConnectionStatus::Online),
        );
        ws.selected_device_id = Some("juno106".to_string());
        ws
    }

    pub fn add_device(&mut self, device: StudioDevice) {
        if self.selected_device_id.is_none() {
            self.selected_device_id = Some(device.id.clone());
        }
        self.devices.push(device);
    }

    pub fn remove_device(&mut self, device_id: &str) -> Option<StudioDevice> {
        if let Some(pos) = self.devices.iter().position(|d| d.id == device_id) {
            let removed = self.devices.remove(pos);
            if self.selected_device_id.as_deref() == Some(device_id) {
                self.selected_device_id = self.devices.first().map(|d| d.id.clone());
            }
            Some(removed)
        } else {
            None
        }
    }

    pub fn get_device(&self, device_id: &str) -> Option<&StudioDevice> {
        self.devices.iter().find(|d| d.id == device_id)
    }

    pub fn get_device_mut(&mut self, device_id: &str) -> Option<&mut StudioDevice> {
        self.devices.iter_mut().find(|d| d.id == device_id)
    }

    pub fn device_count(&self) -> usize {
        self.devices.len()
    }

    pub fn online_count(&self) -> usize {
        self.devices.iter().filter(|d| d.connection_status == DeviceConnectionStatus::Online).count()
    }

    /// Filter studio hardware by device class (Synths, Pedals, Rack FX, Mixers, etc.)
    pub fn devices_by_class(&self, class: DeviceClass) -> Vec<&StudioDevice> {
        self.devices.iter().filter(|d| d.device_class == class).collect()
    }

    /// Full multi-discipline studio rig combining Synths, Pedals, Rack FX, and a Digital Mixer
    pub fn full_rig_studio() -> Self {
        let mut ws = Self::new("Complete Studio Rig");
        ws.add_device(
            StudioDevice::new("juno106", "Roland", "Juno-106", "USB MIDI 1", "USB MIDI 1", 1, 16)
                .with_alias("Juno-106")
                .with_patch("A-11 STRING ENS 1"),
        );
        ws.add_device(
            StudioDevice::new("bigsky", "Strymon", "Strymon BigSky", "MIDI Thru 1", "MIDI Thru 1", 11, 1)
                .with_alias("BigSky Reverb")
                .with_patch("00A CLOUD AMBIENT"),
        );
        ws.add_device(
            StudioDevice::new("cxm1978", "Chase Bliss", "CXM 1978", "MIDI Thru 1", "MIDI Thru 1", 12, 1)
                .with_alias("CXM 1978 Automatone")
                .with_patch("BANK 1 · 1978 HALL"),
        );
        ws.add_device(
            StudioDevice::new("h3000", "Eventide", "Eventide H3000", "Rack MIDI 1", "Rack MIDI 1", 13, 1)
                .with_alias("Eventide H3000")
                .with_patch("512 MICRO PITCH"),
        );
        ws.add_device(
            StudioDevice::new("pcm90", "Lexicon", "Lexicon PCM90", "Rack MIDI 1", "Rack MIDI 1", 14, 1)
                .with_alias("Lexicon PCM90")
                .with_patch("P0 1.2 CONCERT HALL"),
        );
        ws.add_device(
            StudioDevice::new("yamaha_02r", "Yamaha", "02R", "Console MIDI", "Console MIDI", 16, 1)
                .with_alias("Yamaha 02R Console")
                .with_patch("SCENE 01 STUDIO MIX"),
        );
        ws
    }

    /// Converts the entire studio into a collection of Metro Live Tiles
    pub fn to_metro_tiles(&self) -> Vec<MetroTile> {
        self.devices.iter().map(|d| d.to_tile()).collect()
    }

    /// Serializes this studio workspace to a JSON string
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// Deserializes a studio workspace from a JSON string
    pub fn from_json(json_str: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json_str)
    }
}
