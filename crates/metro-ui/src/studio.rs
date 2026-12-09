use std::collections::BTreeMap;
use serde::{Deserialize, Serialize};
use crate::icon::{SynthGlyph, SynthHardwareGraphic};
use crate::layout::{DeviceClass, MetroTile, SynthCapabilities};
use crate::theme::HardwarePaletteResolver;

/// Grouping mode for the scalable My Studio workspace.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StudioGroupBy {
    /// Separate studio sections by hardware class (Mixers, Synths, Drums, Pedals, Rack FX)
    #[default]
    ByCategory,
    /// Group devices by physical MIDI interface port, sorted by MIDI channel
    ByMidiPort,
    /// Single unified grid/list
    Flat,
}

/// Visual density mode for My Studio.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StudioViewMode {
    /// Uniform calm dark Metro cards with 4px hardware color rails
    #[default]
    Cards,
    /// Compact 1U horizontal rack strips for scanning 20-50+ MIDI devices on one screen
    RackStrips,
}

/// Interactive filter and layout state for rendering a [`StudioWorkspace`].
#[derive(Debug, Default, Clone)]
pub struct StudioFilter {
    pub query: String,
    pub class_filter: Option<DeviceClass>,
    pub group_by: StudioGroupBy,
    pub view_mode: StudioViewMode,
}

/// A grouped slice of studio devices ready for UI rendering.
#[derive(Debug, Clone)]
pub struct StudioSection<'a> {
    pub title: String,
    pub accent_hex: String,
    pub devices: Vec<&'a StudioDevice>,
    pub online_count: usize,
}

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

    /// Signature hardware colorway hex (used for the 4px card/rack accent rail & CTA).
    pub fn accent_color_hex(&self) -> String {
        HardwarePaletteResolver::resolve(&self.manufacturer, &self.model)
            .palette
            .col1
    }

    /// True if this device matches a free-text studio filter query (name, alias, port, channel, patch).
    pub fn matches_query(&self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        let ch_long = format!("ch {}", self.midi_channel);
        let ch_short = format!("ch{}", self.midi_channel);
        let ch_padded = format!("ch {:02}", self.midi_channel);
        self.user_alias.to_lowercase().contains(&q)
            || self.manufacturer.to_lowercase().contains(&q)
            || self.model.to_lowercase().contains(&q)
            || self.midi_in_port.to_lowercase().contains(&q)
            || self.midi_out_port.to_lowercase().contains(&q)
            || self.active_patch_name.to_lowercase().contains(&q)
            || self.device_class.short_badge().to_lowercase().contains(&q)
            || ch_long.contains(&q)
            || ch_short.contains(&q)
            || ch_padded.contains(&q)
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

    /// Returns `(online, syncing, offline_or_virtual)` device counts for the studio status bar.
    pub fn status_counts(&self) -> (usize, usize, usize) {
        let mut online = 0;
        let mut syncing = 0;
        let mut other = 0;
        for d in &self.devices {
            match d.connection_status {
                DeviceConnectionStatus::Online => online += 1,
                DeviceConnectionStatus::Syncing => syncing += 1,
                DeviceConnectionStatus::Offline | DeviceConnectionStatus::Virtual => other += 1,
            }
        }
        (online, syncing, other)
    }

    /// Number of distinct physical MIDI ports currently assigned across studio devices.
    pub fn port_count(&self) -> usize {
        let mut ports = std::collections::HashSet::new();
        for d in &self.devices {
            ports.insert(d.midi_in_port.as_str());
        }
        ports.len()
    }

    /// Filters and groups configured studio hardware into clean renderable sections.
    pub fn filtered_sections(&self, filter: &StudioFilter) -> Vec<StudioSection<'_>> {
        let matched: Vec<&StudioDevice> = self
            .devices
            .iter()
            .filter(|d| {
                if let Some(cls) = filter.class_filter {
                    if d.device_class != cls {
                        return false;
                    }
                }
                d.matches_query(&filter.query)
            })
            .collect();

        if matched.is_empty() {
            return Vec::new();
        }

        match filter.group_by {
            StudioGroupBy::Flat => {
                let online_count = matched
                    .iter()
                    .filter(|d| d.connection_status == DeviceConnectionStatus::Online)
                    .count();
                vec![StudioSection {
                    title: "ALL CONFIGURED HARDWARE".to_string(),
                    accent_hex: "#ff5500".to_string(),
                    devices: matched,
                    online_count,
                }]
            }
            StudioGroupBy::ByMidiPort => {
                let mut by_port: BTreeMap<&str, Vec<&StudioDevice>> = BTreeMap::new();
                for dev in matched {
                    by_port.entry(dev.midi_in_port.as_str()).or_default().push(dev);
                }
                by_port
                    .into_iter()
                    .map(|(port, mut items)| {
                        items.sort_by_key(|d| (d.midi_channel, d.user_alias.as_str()));
                        let online_count = items
                            .iter()
                            .filter(|d| d.connection_status == DeviceConnectionStatus::Online)
                            .count();
                        StudioSection {
                            title: format!("MIDI PORT · {}", port.to_uppercase()),
                            accent_hex: "#38bdf8".to_string(),
                            devices: items,
                            online_count,
                        }
                    })
                    .collect()
            }
            StudioGroupBy::ByCategory => {
                let order: [(DeviceClass, &str, &str); 6] = [
                    (DeviceClass::DigitalMixer, "DIGITAL MIXERS", "#d97706"),
                    (DeviceClass::Synthesizer, "SYNTHESIZERS", "#ff5500"),
                    (DeviceClass::DrumMachine, "DRUM MACHINES", "#dc2626"),
                    (DeviceClass::GuitarPedal, "GUITAR PEDALBOARD", "#0057b8"),
                    (DeviceClass::RackEffects, "OUTBOARD RACK FX", "#10b981"),
                    (DeviceClass::MidiUtility, "MIDI UTILITIES & CONTROLLERS", "#8b5cf6"),
                ];
                let mut sections = Vec::new();
                for (cls, heading, accent) in order {
                    let items: Vec<&StudioDevice> = matched
                        .iter()
                        .copied()
                        .filter(|d| d.device_class == cls)
                        .collect();
                    if !items.is_empty() {
                        let online_count = items
                            .iter()
                            .filter(|d| d.connection_status == DeviceConnectionStatus::Online)
                            .count();
                        sections.push(StudioSection {
                            title: heading.to_string(),
                            accent_hex: accent.to_string(),
                            devices: items,
                            online_count,
                        });
                    }
                }
                sections
            }
        }
    }

    /// Scalable 16-device multi-discipline studio rig (Digital Mixers, Synths, Drums, Pedals, Rack FX).
    pub fn pro_rig_studio() -> Self {
        let mut ws = Self::new("Pro MIDI Studio Rig");
        // Digital Mixers
        ws.add_device(
            StudioDevice::new("dm2000", "Yamaha", "DM2000VCM", "Console MIDI (Port A)", "Console MIDI (Port A)", 16, 1)
                .with_alias("Yamaha DM2000VCM")
                .with_patch("SCENE 04 · MASTER MIX")
                .with_status(DeviceConnectionStatus::Online),
        );
        ws.add_device(
            StudioDevice::new("dm4800", "Tascam", "DM-4800", "Console MIDI (Port A)", "Console MIDI (Port A)", 15, 2)
                .with_alias("Tascam DM-4800")
                .with_patch("PROJ 12 · TRACKING")
                .with_status(DeviceConnectionStatus::Online),
        );
        ws.add_device(
            StudioDevice::new("d8b", "Mackie", "d8b V5", "Console MIDI (Port A)", "Console MIDI (Port A)", 14, 1)
                .with_alias("Mackie d8b V5")
                .with_patch("SNAP 08 · DRUM BUS")
                .with_status(DeviceConnectionStatus::Offline),
        );
        // Synthesizers
        ws.add_device(
            StudioDevice::new("juno106", "Roland", "Juno-106", "USB MIDI 1 (Main Keys)", "USB MIDI 1 (Main Keys)", 1, 16)
                .with_alias("Juno-106")
                .with_patch("A-11 STRING ENS 1")
                .with_status(DeviceConnectionStatus::Online),
        );
        ws.add_device(
            StudioDevice::new("dx7", "Yamaha", "DX7-II FD", "USB MIDI 1 (Main Keys)", "USB MIDI 1 (Main Keys)", 2, 1)
                .with_alias("DX7-II FD")
                .with_patch("INT 01 · E.PIANO 1")
                .with_status(DeviceConnectionStatus::Online),
        );
        ws.add_device(
            StudioDevice::new("sub37", "Moog", "Subsequent 37", "USB MIDI 1 (Main Keys)", "USB MIDI 1 (Main Keys)", 3, 1)
                .with_alias("Subsequent 37")
                .with_patch("01 FAT ANALOG LEAD")
                .with_status(DeviceConnectionStatus::Online),
        );
        ws.add_device(
            StudioDevice::new("prophet5", "Sequential", "Prophet-5", "USB MIDI 1 (Main Keys)", "USB MIDI 1 (Main Keys)", 4, 1)
                .with_alias("Prophet-5 Rev 4")
                .with_patch("41 BRASS SWELL")
                .with_status(DeviceConnectionStatus::Syncing),
        );
        ws.add_device(
            StudioDevice::new("ms20", "Korg", "MS-20", "USB MIDI 2 (Analog Bay)", "USB MIDI 2 (Analog Bay)", 5, 1)
                .with_alias("Korg MS-20")
                .with_patch("PATCH 09 · ACID LEAD")
                .with_status(DeviceConnectionStatus::Online),
        );
        ws.add_device(
            StudioDevice::new("nordlead", "Clavia", "Nord Lead 2X", "USB MIDI 2 (Analog Bay)", "USB MIDI 2 (Analog Bay)", 6, 1)
                .with_alias("Nord Lead 2X")
                .with_patch("P04 · SUPER SAW")
                .with_status(DeviceConnectionStatus::Online),
        );
        ws.add_device(
            StudioDevice::new("tb303", "Roland", "TB-303", "USB MIDI 2 (Analog Bay)", "USB MIDI 2 (Analog Bay)", 7, 1)
                .with_alias("TB-303 Bass Line")
                .with_patch("PAT 03 · ACID SQUELCH")
                .with_status(DeviceConnectionStatus::Online),
        );
        // Drum Machines
        ws.add_device(
            StudioDevice::new("tr808", "Roland", "TR-808", "USB MIDI 2 (Analog Bay)", "USB MIDI 2 (Analog Bay)", 10, 1)
                .with_alias("TR-808 Rhythm")
                .with_patch("BASIC PATTERN 01 A")
                .with_status(DeviceConnectionStatus::Online),
        );
        // Guitar Pedals
        ws.add_device(
            StudioDevice::new("bigsky", "Strymon", "Strymon BigSky", "Pedalboard MIDI Loop", "Pedalboard MIDI Loop", 11, 1)
                .with_alias("Strymon BigSky")
                .with_patch("00A · CLOUD AMBIENT")
                .with_status(DeviceConnectionStatus::Online),
        );
        ws.add_device(
            StudioDevice::new("cxm1978", "Chase Bliss", "CXM 1978", "Pedalboard MIDI Loop", "Pedalboard MIDI Loop", 12, 1)
                .with_alias("CXM 1978 Automatone")
                .with_patch("BANK 1 · 1978 HALL")
                .with_status(DeviceConnectionStatus::Online),
        );
        // Outboard Rack FX
        ws.add_device(
            StudioDevice::new("h3000", "Eventide", "Eventide H3000", "Rack MIDI 1 (Outboard)", "Rack MIDI 1 (Outboard)", 13, 1)
                .with_alias("Eventide H3000 D/SE")
                .with_patch("512 · MICRO PITCH")
                .with_status(DeviceConnectionStatus::Online),
        );
        ws.add_device(
            StudioDevice::new("pcm90", "Lexicon", "Lexicon PCM90", "Rack MIDI 1 (Outboard)", "Rack MIDI 1 (Outboard)", 14, 1)
                .with_alias("Lexicon PCM90")
                .with_patch("P0 1.2 · CONCERT HALL")
                .with_status(DeviceConnectionStatus::Online),
        );
        ws.add_device(
            StudioDevice::new("tc2290", "TC Electronic", "TC 2290", "Rack MIDI 1 (Outboard)", "Rack MIDI 1 (Outboard)", 15, 1)
                .with_alias("TC Electronic 2290")
                .with_patch("PRESET 18 · PAN DELAY")
                .with_status(DeviceConnectionStatus::Online),
        );
        ws.selected_device_id = Some("juno106".to_string());
        ws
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
