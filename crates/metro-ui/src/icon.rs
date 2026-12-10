use std::path::Path;
use serde::{Deserialize, Serialize};

use crate::registry::HardwareRegistry;

mod generated_device_icons {
    include!(concat!(env!("OUT_DIR"), "/device_icons.rs"));
}

/// High-contrast, minimalist Windows 8 Metro vector glyph types for hardware devices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SynthGlyph {
    Keyboard,
    CompactLead,
    RackModule,
    DrumMachine,
    ModularPatchbay,
    FmAlgorithm,
    VectorJoystick,
    BassComputer,
    GuitarPedal,
    RackEffects,
    DigitalMixer,
}

impl SynthGlyph {
    /// Returns a self-contained, clean SVG vector string for this glyph.
    pub fn to_svg(&self, size_px: u32, color_hex: &str) -> String {
        let path_content = match self {
            SynthGlyph::Keyboard => r#"
              <rect x="4" y="10" width="56" height="32" rx="0" fill="none" stroke="currentColor" stroke-width="2.5" />
              <line x1="4" y1="24" x2="60" y2="24" stroke="currentColor" stroke-width="2" />
              <line x1="10" y1="17" x2="16" y2="17" stroke="currentColor" stroke-width="2" />
              <line x1="22" y1="17" x2="28" y2="17" stroke="currentColor" stroke-width="2" />
              <rect x="34" y="14" width="12" height="6" fill="currentColor" />
              <circle cx="52" cy="17" r="2.5" fill="currentColor" />
              <line x1="12" y1="24" x2="12" y2="42" stroke="currentColor" stroke-width="1.5" />
              <line x1="20" y1="24" x2="20" y2="42" stroke="currentColor" stroke-width="1.5" />
              <line x1="28" y1="24" x2="28" y2="42" stroke="currentColor" stroke-width="1.5" />
              <line x1="36" y1="24" x2="36" y2="42" stroke="currentColor" stroke-width="1.5" />
              <line x1="44" y1="24" x2="44" y2="42" stroke="currentColor" stroke-width="1.5" />
              <line x1="52" y1="24" x2="52" y2="42" stroke="currentColor" stroke-width="1.5" />
              <rect x="10" y="24" width="4" height="11" fill="currentColor" />
              <rect x="18" y="24" width="4" height="11" fill="currentColor" />
              <rect x="34" y="24" width="4" height="11" fill="currentColor" />
              <rect x="42" y="24" width="4" height="11" fill="currentColor" />
              <rect x="50" y="24" width="4" height="11" fill="currentColor" />
            "#,
            SynthGlyph::CompactLead => r#"
              <polygon points="6,38 12,12 56,12 58,38" fill="none" stroke="currentColor" stroke-width="2.5" />
              <line x1="10" y1="24" x2="57" y2="24" stroke="currentColor" stroke-width="2" />
              <circle cx="20" cy="18" r="3" fill="currentColor" />
              <circle cx="32" cy="18" r="3" fill="currentColor" />
              <circle cx="44" cy="18" r="3" fill="currentColor" />
              <line x1="22" y1="24" x2="20" y2="38" stroke="currentColor" stroke-width="1.5" />
              <line x1="34" y1="24" x2="34" y2="38" stroke="currentColor" stroke-width="1.5" />
              <line x1="46" y1="24" x2="48" y2="38" stroke="currentColor" stroke-width="1.5" />
            "#,
            SynthGlyph::RackModule => r#"
              <rect x="2" y="16" width="60" height="20" rx="0" fill="none" stroke="currentColor" stroke-width="2.5" />
              <line x1="7" y1="16" x2="7" y2="36" stroke="currentColor" stroke-width="2" />
              <line x1="57" y1="16" x2="57" y2="36" stroke="currentColor" stroke-width="2" />
              <circle cx="4.5" cy="21" r="1.5" fill="currentColor" />
              <circle cx="4.5" cy="31" r="1.5" fill="currentColor" />
              <circle cx="59.5" cy="21" r="1.5" fill="currentColor" />
              <circle cx="59.5" cy="31" r="1.5" fill="currentColor" />
              <rect x="20" y="20" width="24" height="12" fill="currentColor" />
              <circle cx="13" cy="26" r="3" fill="none" stroke="currentColor" stroke-width="2" />
              <circle cx="50" cy="26" r="3" fill="none" stroke="currentColor" stroke-width="2" />
            "#,
            SynthGlyph::DrumMachine => r#"
              <rect x="4" y="8" width="56" height="36" rx="0" fill="none" stroke="currentColor" stroke-width="2.5" />
              <rect x="10" y="13" width="18" height="8" fill="currentColor" />
              <rect x="34" y="13" width="6" height="5" fill="none" stroke="currentColor" stroke-width="1.5" />
              <rect x="43" y="13" width="6" height="5" fill="none" stroke="currentColor" stroke-width="1.5" />
              <rect x="52" y="13" width="6" height="5" fill="none" stroke="currentColor" stroke-width="1.5" />
              <rect x="34" y="21" width="6" height="5" fill="none" stroke="currentColor" stroke-width="1.5" />
              <rect x="43" y="21" width="6" height="5" fill="none" stroke="currentColor" stroke-width="1.5" />
              <rect x="52" y="21" width="6" height="5" fill="none" stroke="currentColor" stroke-width="1.5" />
              <line x1="4" y1="31" x2="60" y2="31" stroke="currentColor" stroke-width="2" />
              <rect x="8" y="34" width="4" height="7" fill="currentColor" />
              <rect x="14" y="34" width="4" height="7" fill="currentColor" />
              <rect x="20" y="34" width="4" height="7" fill="currentColor" />
              <rect x="26" y="34" width="4" height="7" fill="currentColor" />
              <rect x="34" y="34" width="4" height="7" fill="currentColor" />
              <rect x="40" y="34" width="4" height="7" fill="currentColor" />
              <rect x="46" y="34" width="4" height="7" fill="currentColor" />
              <rect x="52" y="34" width="4" height="7" fill="currentColor" />
            "#,
            SynthGlyph::ModularPatchbay => r#"
              <rect x="6" y="8" width="52" height="36" rx="0" fill="none" stroke="currentColor" stroke-width="2.5" />
              <line x1="6" y1="22" x2="58" y2="22" stroke="currentColor" stroke-width="2" />
              <circle cx="16" cy="15" r="3" fill="currentColor" />
              <circle cx="28" cy="15" r="3" fill="currentColor" />
              <circle cx="40" cy="15" r="3" fill="currentColor" />
              <circle cx="50" cy="15" r="2.5" fill="none" stroke="currentColor" stroke-width="1.5" />
              <circle cx="14" cy="28" r="2" fill="currentColor" />
              <circle cx="24" cy="28" r="2" fill="currentColor" />
              <circle cx="34" cy="28" r="2" fill="currentColor" />
              <circle cx="44" cy="28" r="2" fill="currentColor" />
              <circle cx="14" cy="36" r="2" fill="currentColor" />
              <circle cx="24" cy="36" r="2" fill="currentColor" />
              <circle cx="34" cy="36" r="2" fill="currentColor" />
              <circle cx="44" cy="36" r="2" fill="currentColor" />
              <path d="M 14,28 Q 24,44 34,28" fill="none" stroke="currentColor" stroke-width="2" />
            "#,
            SynthGlyph::FmAlgorithm => r#"
              <rect x="8" y="32" width="12" height="10" fill="none" stroke="currentColor" stroke-width="2" />
              <rect x="26" y="32" width="12" height="10" fill="none" stroke="currentColor" stroke-width="2" />
              <rect x="44" y="32" width="12" height="10" fill="none" stroke="currentColor" stroke-width="2" />
              <rect x="8" y="12" width="12" height="10" fill="currentColor" />
              <rect x="26" y="12" width="12" height="10" fill="currentColor" />
              <rect x="44" y="12" width="12" height="10" fill="currentColor" />
              <line x1="14" y1="22" x2="14" y2="32" stroke="currentColor" stroke-width="2" />
              <line x1="32" y1="22" x2="32" y2="32" stroke="currentColor" stroke-width="2" />
              <line x1="50" y1="22" x2="50" y2="32" stroke="currentColor" stroke-width="2" />
              <line x1="14" y1="42" x2="50" y2="42" stroke="currentColor" stroke-width="2" />
            "#,
            SynthGlyph::VectorJoystick => r#"
              <polygon points="32,6 56,26 32,46 8,26" fill="none" stroke="currentColor" stroke-width="2" />
              <line x1="32" y1="6" x2="32" y2="46" stroke="currentColor" stroke-width="1.5" stroke-dasharray="2,2" />
              <line x1="8" y1="26" x2="56" y2="26" stroke="currentColor" stroke-width="1.5" stroke-dasharray="2,2" />
              <circle cx="36" cy="22" r="4.5" fill="currentColor" />
              <rect x="30" y="4" width="4" height="4" fill="currentColor" />
              <rect x="54" y="24" width="4" height="4" fill="currentColor" />
              <rect x="30" y="44" width="4" height="4" fill="currentColor" />
              <rect x="6" y="24" width="4" height="4" fill="currentColor" />
            "#,
            SynthGlyph::BassComputer => r#"
              <rect x="6" y="12" width="52" height="28" rx="0" fill="none" stroke="currentColor" stroke-width="2.5" />
              <rect x="12" y="17" width="10" height="7" fill="currentColor" />
              <circle cx="30" cy="20" r="3" fill="currentColor" />
              <circle cx="42" cy="20" r="3" fill="currentColor" />
              <circle cx="50" cy="20" r="3" fill="currentColor" />
              <line x1="6" y1="28" x2="58" y2="28" stroke="currentColor" stroke-width="2" />
              <circle cx="14" cy="33" r="2" fill="currentColor" />
              <circle cx="22" cy="33" r="2" fill="currentColor" />
              <circle cx="30" cy="33" r="2" fill="currentColor" />
              <circle cx="38" cy="33" r="2" fill="currentColor" />
              <circle cx="46" cy="33" r="2" fill="currentColor" />
            "#,
            SynthGlyph::GuitarPedal => r#"
              <rect x="10" y="6" width="44" height="40" fill="none" stroke="currentColor" stroke-width="2.5" />
              <rect x="22" y="10" width="20" height="7" fill="currentColor" />
              <circle cx="18" cy="24" r="3" fill="currentColor" />
              <circle cx="32" cy="24" r="3" fill="currentColor" />
              <circle cx="46" cy="24" r="3" fill="currentColor" />
              <circle cx="18" cy="38" r="3.5" fill="none" stroke="currentColor" stroke-width="2" />
              <circle cx="32" cy="38" r="3.5" fill="none" stroke="currentColor" stroke-width="2" />
              <circle cx="46" cy="38" r="3.5" fill="none" stroke="currentColor" stroke-width="2" />
            "#,
            SynthGlyph::RackEffects => r#"
              <rect x="2" y="12" width="60" height="28" fill="none" stroke="currentColor" stroke-width="2.5" />
              <line x1="7" y1="12" x2="7" y2="40" stroke="currentColor" stroke-width="2" />
              <line x1="57" y1="12" x2="57" y2="40" stroke="currentColor" stroke-width="2" />
              <rect x="12" y="17" width="22" height="10" fill="currentColor" />
              <line x1="12" y1="33" x2="34" y2="33" stroke="currentColor" stroke-width="2.5" />
              <circle cx="46" cy="26" r="6" fill="none" stroke="currentColor" stroke-width="2.5" />
              <circle cx="46" cy="26" r="2" fill="currentColor" />
            "#,
            SynthGlyph::DigitalMixer => r#"
              <rect x="4" y="8" width="56" height="36" fill="none" stroke="currentColor" stroke-width="2.5" />
              <line x1="4" y1="19" x2="60" y2="19" stroke="currentColor" stroke-width="2" />
              <rect x="10" y="11" width="18" height="5" fill="currentColor" />
              <rect x="34" y="11" width="20" height="5" fill="none" stroke="currentColor" stroke-width="1.5" />
              <line x1="14" y1="23" x2="14" y2="40" stroke="currentColor" stroke-width="2" />
              <rect x="11" y="28" width="6" height="4" fill="currentColor" />
              <line x1="26" y1="23" x2="26" y2="40" stroke="currentColor" stroke-width="2" />
              <rect x="23" y="33" width="6" height="4" fill="currentColor" />
              <line x1="38" y1="23" x2="38" y2="40" stroke="currentColor" stroke-width="2" />
              <rect x="35" y="26" width="6" height="4" fill="currentColor" />
              <line x1="50" y1="23" x2="50" y2="40" stroke="currentColor" stroke-width="2" />
              <rect x="47" y="31" width="6" height="4" fill="currentColor" />
            "#,
        };

        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 64 52" style="color: {color}; display: inline-block; vertical-align: middle;">{paths}</svg>"#,
            size = size_px,
            color = color_hex,
            paths = path_content
        )
    }

    /// Automatically maps a device model and manufacturer to its authentic Metro vector glyph
    /// via the unified declarative `HardwareRegistry`.
    pub fn for_model(manufacturer: &str, model: &str) -> Self {
        HardwareRegistry::resolve(manufacturer, model, "").glyph
    }
}

/// Authentic Real-Life Hardware Vector Illustrations in Windows 8 Metro Style.
/// Each illustration is maintained as a standalone `.svg` file under
/// `crates/metro-ui/assets/hardware/` and embedded at compile time with zero runtime I/O.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SynthHardwareGraphic {
    // Synthesizers & Drum Machines
    RolandJuno106,
    RolandTb303,
    RolandTr808,
    YamahaDx7,
    KorgMs20,
    SequentialProphet5,
    MoogSubsequent37,
    ClaviaNordLead,
    CasioRz1,
    EnsoniqFizmo,
    EmuOrbit3,
    WaldorfBlofeld,
    // MIDI Guitar Pedals, V-Guitar & Classic MIDI Guitars
    #[serde(rename = "strymon_bigsky")]
    StrymonBigSky,
    ChaseBlissCxm1978,
    #[serde(rename = "roland_vg8")]
    RolandVg8,
    #[serde(rename = "roland_vg88")]
    RolandVg88,
    #[serde(rename = "roland_vg99")]
    RolandVg99,
    #[serde(rename = "roland_vb99")]
    RolandVb99,
    #[serde(rename = "roland_gr55")]
    RolandGr55,
    #[serde(rename = "boss_gp10")]
    BossGp10,
    #[serde(rename = "boss_sy1000")]
    BossSy1000,
    #[serde(rename = "boss_gm800")]
    BossGm800,
    #[serde(rename = "yamaha_g10c")]
    YamahaG10c,
    #[serde(rename = "casio_pg380")]
    CasioPg380,
    #[serde(rename = "casio_dg20")]
    CasioDg20,
    #[serde(rename = "korg_z3")]
    KorgZ3,
    #[serde(rename = "axon_ax100")]
    AxonAx100,
    #[serde(rename = "boss_500_series")]
    Boss500Series,
    #[serde(rename = "boss_gt1000")]
    BossGt1000,
    #[serde(rename = "boss_es8")]
    BossEs8,
    #[serde(rename = "strymon_timeline")]
    StrymonTimeline,
    #[serde(rename = "strymon_nightsky")]
    StrymonNightSky,
    #[serde(rename = "eventide_h90")]
    EventideH90,
    #[serde(rename = "chase_bliss_mood")]
    ChaseBlissMood,
    #[serde(rename = "line6_hx_stomp")]
    Line6HxStomp,
    #[serde(rename = "line6_helix_floor")]
    Line6HelixFloor,
    #[serde(rename = "meris_lvx")]
    MerisLvx,
    #[serde(rename = "empress_zoia")]
    EmpressZoia,
    #[serde(rename = "hologram_microcosm")]
    HologramMicrocosm,
    // MIDI Wind Controllers & Wind Synthesizers
    #[serde(rename = "akai_ewi4000s")]
    AkaiEwi4000s,
    #[serde(rename = "akai_ewi5000")]
    AkaiEwi5000,
    #[serde(rename = "yamaha_wx5")]
    YamahaWx5,
    #[serde(rename = "yamaha_vl70m")]
    YamahaVl70m,
    #[serde(rename = "yamaha_yds150")]
    YamahaYds150,
    #[serde(rename = "roland_ae30_pro")]
    RolandAe30Pro,
    #[serde(rename = "casio_dh100")]
    CasioDh100,
    #[serde(rename = "berglund_nuevi")]
    BerglundNuevi,
    #[serde(rename = "berglund_nurad")]
    BerglundNurad,
    // Weird & Expressive MIDI Instruments (MPE Grids, Hand-Drums, Accordions, Theremins, Keytars)
    #[serde(rename = "yamaha_tenori_on")]
    YamahaTenoriOn,
    #[serde(rename = "buchla_thunder")]
    BuchlaThunder,
    #[serde(rename = "buchla_lightning2")]
    BuchlaLightning2,
    #[serde(rename = "haken_continuum")]
    HakenContinuum,
    #[serde(rename = "roger_linn_linnstrument")]
    RogerLinnLinnstrument,
    #[serde(rename = "roli_seaboard")]
    RoliSeaboard,
    #[serde(rename = "snyderphonics_manta")]
    SnyderphonicsManta,
    #[serde(rename = "expressive_e_osmose")]
    ExpressiveEOsmose,
    #[serde(rename = "roland_handsonic")]
    RolandHandsonic,
    #[serde(rename = "roland_octapad")]
    RolandOctapad,
    #[serde(rename = "alternate_mode_malletkat")]
    AlternateModeMalletkat,
    #[serde(rename = "zendrum_zx")]
    ZendrumZx,
    #[serde(rename = "yamaha_dtx_multi12")]
    YamahaDtxMulti12,
    #[serde(rename = "roland_v_accordion")]
    RolandVAccordion,
    #[serde(rename = "suzuki_omnichord")]
    SuzukiOmnichord,
    #[serde(rename = "eigenlabs_eigenharp")]
    EigenlabsEigenharp,
    #[serde(rename = "yamaha_miburi")]
    YamahaMiburi,
    #[serde(rename = "artiphon_instrument1")]
    ArtiphonInstrument1,
    #[serde(rename = "moog_theremini")]
    MoogTheremini,
    #[serde(rename = "korg_kaoss_pad")]
    KorgKaossPad,
    #[serde(rename = "roland_pk5a")]
    RolandPk5a,
    #[serde(rename = "keith_mcmillen_12step")]
    KeithMcMillen12Step,
    #[serde(rename = "yamaha_kx5")]
    YamahaKx5,
    #[serde(rename = "yamaha_shs10")]
    YamahaShs10,
    #[serde(rename = "roland_ax_edge")]
    RolandAxEdge,
    #[serde(rename = "korg_rk100s")]
    KorgRk100s,
    // MIDI Studio Rack Effects
    EventideH3000,
    LexiconPcm90,
    #[serde(rename = "tc_electronic_2290")]
    TcElectronic2290,
    // Yamaha Digital Mixers
    #[serde(rename = "yamaha_03d")]
    Yamaha03D,
    #[serde(rename = "yamaha_01v96")]
    Yamaha01V96,
    #[serde(rename = "yamaha_02r")]
    Yamaha02R,
    #[serde(rename = "yamaha_02r96")]
    Yamaha02R96,
    YamahaDm1000,
    YamahaDm2000,
    // Tascam Digital Mixers
    TascamTmD1000,
    TascamTmD4000,
    TascamDm24,
    TascamDm3200,
    TascamDm4800,
    TascamTmD8000,
    // Roland Digital Mixers
    RolandVm3100,
    RolandVmC7100,
    RolandVmC7200,
    RolandVs1680,
    RolandVs2480,
    RolandM480,
    // Mackie, Panasonic & Behringer Digital Mixers
    MackieD8b,
    MackieDxb,
    MackieTt24,
    PanasonicWrDa7,
    BehringerX32,
    // Generic Fallback
    GenericKeyboard,
}

impl SynthHardwareGraphic {
    /// Returns the display name of this hardware illustration.
    pub fn display_name(&self) -> &'static str {
        match self {
            SynthHardwareGraphic::RolandJuno106 => "Roland Juno-106",
            SynthHardwareGraphic::RolandTb303 => "Roland TB-303 Bass Line",
            SynthHardwareGraphic::RolandTr808 => "Roland TR-808 Rhythm Composer",
            SynthHardwareGraphic::YamahaDx7 => "Yamaha DX7-II FD",
            SynthHardwareGraphic::KorgMs20 => "Korg MS-20 Semi-Modular",
            SynthHardwareGraphic::SequentialProphet5 => "Sequential Circuits Prophet-5",
            SynthHardwareGraphic::MoogSubsequent37 => "Moog Subsequent 37",
            SynthHardwareGraphic::ClaviaNordLead => "Clavia Nord Lead 2X",
            SynthHardwareGraphic::CasioRz1 => "Casio RZ-1 Sampling Drum Machine",
            SynthHardwareGraphic::EnsoniqFizmo => "Ensoniq Fizmo Transwave",
            SynthHardwareGraphic::EmuOrbit3 => "E-MU Orbit-3 1U Rack",
            SynthHardwareGraphic::WaldorfBlofeld => "Waldorf Blofeld Desktop",
            SynthHardwareGraphic::StrymonBigSky => "Strymon BigSky Reverb Pedal",
            SynthHardwareGraphic::ChaseBlissCxm1978 => "Chase Bliss CXM 1978 Automatone",
            SynthHardwareGraphic::RolandVg8 => "Roland VG-8 / VG-8EX V-Guitar",
            SynthHardwareGraphic::RolandVg88 => "Roland VG-88 / V2 V-Guitar",
            SynthHardwareGraphic::RolandVg99 => "Roland VG-99 Dual COSM V-Guitar",
            SynthHardwareGraphic::RolandVb99 => "Roland VB-99 Dual COSM V-Bass",
            SynthHardwareGraphic::RolandGr55 => "Roland GR-55 Guitar Synthesizer",
            SynthHardwareGraphic::BossGp10 => "BOSS GP-10 GK Guitar Processor",
            SynthHardwareGraphic::BossSy1000 => "BOSS SY-1000 / VG-800 Flagship",
            SynthHardwareGraphic::BossGm800 => "BOSS GM-800 ZEN-Core Guitar Synth",
            SynthHardwareGraphic::YamahaG10c => "Yamaha G10 / G10C Ultrasonic MIDI Guitar",
            SynthHardwareGraphic::CasioPg380 => "Casio PG-380 / MG-510 MIDI Guitar",
            SynthHardwareGraphic::CasioDg20 => "Casio DG-20 Digital Synth-Guitar",
            SynthHardwareGraphic::KorgZ3 => "Korg Z3 4-Op FM Guitar Synthesizer",
            SynthHardwareGraphic::AxonAx100 => "Axon AX-100 MkII Neural GK-13 Converter",
            SynthHardwareGraphic::Boss500Series => "BOSS DD-500 / MD-500 / RV-500 Pedal",
            SynthHardwareGraphic::BossGt1000 => "BOSS GT-1000 / CORE AIRD Processor",
            SynthHardwareGraphic::BossEs8 => "BOSS ES-8 8-Loop MIDI Switcher",
            SynthHardwareGraphic::StrymonTimeline => "Strymon TimeLine / Volante Delay",
            SynthHardwareGraphic::StrymonNightSky => "Strymon NightSky Time-Warped Reverb",
            SynthHardwareGraphic::EventideH90 => "Eventide H90 / H9 Max Harmonizer",
            SynthHardwareGraphic::ChaseBlissMood => "Chase Bliss MOOD MKII Micro-Looper",
            SynthHardwareGraphic::Line6HxStomp => "Line 6 HX Stomp Compact Processor",
            SynthHardwareGraphic::Line6HelixFloor => "Line 6 Helix Floor Dual-DSP Deck",
            SynthHardwareGraphic::MerisLvx => "Meris LVX / MercuryX Modular Pedal",
            SynthHardwareGraphic::EmpressZoia => "Empress Effects ZOIA Modular Grid",
            SynthHardwareGraphic::HologramMicrocosm => "Hologram Microcosm Granular Looper",
            SynthHardwareGraphic::AkaiEwi4000s => "Akai EWI4000s / EWI1000 Wind Synth",
            SynthHardwareGraphic::AkaiEwi5000 => "Akai EWI5000 / EWI Solo Wind Instrument",
            SynthHardwareGraphic::YamahaWx5 => "Yamaha WX5 / WX7 / WX11 Wind Controller",
            SynthHardwareGraphic::YamahaVl70m => "Yamaha VL70-m Virtual Acoustic Wind Synth",
            SynthHardwareGraphic::YamahaYds150 => "Yamaha YDS-150 Digital Saxophone",
            SynthHardwareGraphic::RolandAe30Pro => "Roland Aerophone Pro AE-30 / AE-20",
            SynthHardwareGraphic::CasioDh100 => "Casio DH-100 Digital Horn",
            SynthHardwareGraphic::BerglundNuevi => "Berglund NuEVI Valve Wind Controller",
            SynthHardwareGraphic::BerglundNurad => "Berglund NuRAD EWI Wind Controller",
            SynthHardwareGraphic::YamahaTenoriOn => "Yamaha Tenori-On 16x16 LED Matrix",
            SynthHardwareGraphic::BuchlaThunder => "Buchla Thunder Multi-Touch Controller",
            SynthHardwareGraphic::BuchlaLightning2 => "Buchla Lightning II Infrared Wands",
            SynthHardwareGraphic::HakenContinuum => "Haken Continuum Fingerboard MPE+",
            SynthHardwareGraphic::RogerLinnLinnstrument => "Roger Linn LinnStrument 3D MPE Grid",
            SynthHardwareGraphic::RoliSeaboard => "ROLI Seaboard RISE / GRAND 5D Keywave",
            SynthHardwareGraphic::SnyderphonicsManta => "Snyderphonics Manta 48-Hex Capacitive",
            SynthHardwareGraphic::ExpressiveEOsmose => "Expressive E Osmose 3D Keybed Synth",
            SynthHardwareGraphic::RolandHandsonic => "Roland HandSonic HPD-15 / HPD-20",
            SynthHardwareGraphic::RolandOctapad => "Roland Octapad PAD-8 / PAD-80 / SPD-30",
            SynthHardwareGraphic::AlternateModeMalletkat => "Alternate Mode MalletKAT Pro / Grand",
            SynthHardwareGraphic::ZendrumZx => "Zendrum ZX Wearable Finger-Drum Board",
            SynthHardwareGraphic::YamahaDtxMulti12 => "Yamaha DTX-MULTI 12 Percussion Pad",
            SynthHardwareGraphic::RolandVAccordion => "Roland V-Accordion FR-8x / FR-4x",
            SynthHardwareGraphic::SuzukiOmnichord => "Suzuki Omnichord OM-200M / QChord QC-1",
            SynthHardwareGraphic::EigenlabsEigenharp => "Eigenlabs Eigenharp Alpha 3D Instrument",
            SynthHardwareGraphic::YamahaMiburi => "Yamaha Miburi 1994 Wearable MIDI Suit",
            SynthHardwareGraphic::ArtiphonInstrument1 => "Artiphon Instrument 1 Multi-Mode MPE",
            SynthHardwareGraphic::MoogTheremini => "Moog Theremini Pitch-Quantized Theremin",
            SynthHardwareGraphic::KorgKaossPad => "Korg Kaoss Pad KP3+ / Kaossilator Pro",
            SynthHardwareGraphic::RolandPk5a => "Roland PK-5A 13-Pedal MIDI Bassboard",
            SynthHardwareGraphic::KeithMcMillen12Step => "Keith McMillen 12 Step Backlit Foot MIDI",
            SynthHardwareGraphic::YamahaKx5 => "Yamaha KX5 1984 Brushed-Silver Keytar",
            SynthHardwareGraphic::YamahaShs10 => "Yamaha SHS-10 80s Red FM Mini-Keytar",
            SynthHardwareGraphic::RolandAxEdge => "Roland AX-Edge / AX-7 / AX-Synth Keytar",
            SynthHardwareGraphic::KorgRk100s => "Korg RK-100S Crimson Wood Keytar",
            SynthHardwareGraphic::EventideH3000 => "Eventide H3000 Ultra-Harmonizer",
            SynthHardwareGraphic::LexiconPcm90 => "Lexicon PCM90 Digital Reverb",
            SynthHardwareGraphic::TcElectronic2290 => "TC Electronic 2290 Dynamic Delay",
            SynthHardwareGraphic::Yamaha03D => "Yamaha 03D Digital Console",
            SynthHardwareGraphic::Yamaha01V96 => "Yamaha 01V96 / 01V96i Rack Console",
            SynthHardwareGraphic::Yamaha02R => "Yamaha 02R Digital Console",
            SynthHardwareGraphic::Yamaha02R96 => "Yamaha 02R96VCM 96kHz Console",
            SynthHardwareGraphic::YamahaDm1000 => "Yamaha DM1000 Production Console",
            SynthHardwareGraphic::YamahaDm2000 => "Yamaha DM2000VCM Flagship Console",
            SynthHardwareGraphic::TascamTmD1000 => "Tascam TM-D1000 Digital Mixer",
            SynthHardwareGraphic::TascamTmD4000 => "Tascam TM-D4000 Studio Console",
            SynthHardwareGraphic::TascamDm24 => "Tascam DM-24 96kHz Console",
            SynthHardwareGraphic::TascamDm3200 => "Tascam DM-3200 Production Console",
            SynthHardwareGraphic::TascamDm4800 => "Tascam DM-4800 Flagship Console",
            SynthHardwareGraphic::TascamTmD8000 => "Tascam TM-D8000 Inline Console",
            SynthHardwareGraphic::RolandVm3100 => "Roland VM-3100Pro V-Mixing Station",
            SynthHardwareGraphic::RolandVmC7100 => "Roland VM-C7100 Rack Console",
            SynthHardwareGraphic::RolandVmC7200 => "Roland VM-C7200 Flagship Console",
            SynthHardwareGraphic::RolandVs1680 => "Roland VS-1680 V-Studio",
            SynthHardwareGraphic::RolandVs2480 => "Roland VS-2480 Motorized V-Studio",
            SynthHardwareGraphic::RolandM480 => "Roland M-480 / M-400 V-Mixer",
            SynthHardwareGraphic::MackieD8b => "Mackie d8b Digital 8-Bus",
            SynthHardwareGraphic::MackieDxb => "Mackie DXB Dual-Screen Console",
            SynthHardwareGraphic::MackieTt24 => "Mackie TT24 Digital Console",
            SynthHardwareGraphic::PanasonicWrDa7 => "Panasonic Ramsa WR-DA7",
            SynthHardwareGraphic::BehringerX32 => "Behringer X32 Digital Mixer",
            SynthHardwareGraphic::GenericKeyboard => "Synthesizer Workstation",
        }
    }

    /// Returns the raw compile-time embedded `.svg` document for this device.
    pub fn raw_svg(&self) -> &'static str {
        match self {
            SynthHardwareGraphic::RolandJuno106 => include_str!("../assets/hardware/synths/roland_juno106.svg"),
            SynthHardwareGraphic::RolandTb303 => include_str!("../assets/hardware/synths/roland_tb303.svg"),
            SynthHardwareGraphic::RolandTr808 => include_str!("../assets/hardware/synths/roland_tr808.svg"),
            SynthHardwareGraphic::YamahaDx7 => include_str!("../assets/hardware/synths/yamaha_dx7.svg"),
            SynthHardwareGraphic::KorgMs20 => include_str!("../assets/hardware/synths/korg_ms20.svg"),
            SynthHardwareGraphic::SequentialProphet5 => include_str!("../assets/hardware/synths/sequential_prophet5.svg"),
            SynthHardwareGraphic::MoogSubsequent37 => include_str!("../assets/hardware/synths/moog_subsequent37.svg"),
            SynthHardwareGraphic::ClaviaNordLead => include_str!("../assets/hardware/synths/clavia_nord_lead.svg"),
            SynthHardwareGraphic::CasioRz1 => include_str!("../assets/hardware/synths/casio_rz1.svg"),
            SynthHardwareGraphic::EnsoniqFizmo => include_str!("../assets/hardware/synths/ensoniq_fizmo.svg"),
            SynthHardwareGraphic::EmuOrbit3 => include_str!("../assets/hardware/synths/emu_orbit3.svg"),
            SynthHardwareGraphic::WaldorfBlofeld => include_str!("../assets/hardware/synths/waldorf_blofeld.svg"),
            SynthHardwareGraphic::StrymonBigSky => include_str!("../assets/hardware/pedals/strymon_bigsky.svg"),
            SynthHardwareGraphic::ChaseBlissCxm1978 => include_str!("../assets/hardware/pedals/chase_bliss_cxm1978.svg"),
            SynthHardwareGraphic::RolandVg8 => include_str!("../assets/hardware/pedals/roland_vg8.svg"),
            SynthHardwareGraphic::RolandVg88 => include_str!("../assets/hardware/pedals/roland_vg88.svg"),
            SynthHardwareGraphic::RolandVg99 => include_str!("../assets/hardware/pedals/roland_vg99.svg"),
            SynthHardwareGraphic::RolandVb99 => include_str!("../assets/hardware/pedals/roland_vb99.svg"),
            SynthHardwareGraphic::RolandGr55 => include_str!("../assets/hardware/pedals/roland_gr55.svg"),
            SynthHardwareGraphic::BossGp10 => include_str!("../assets/hardware/pedals/boss_gp10.svg"),
            SynthHardwareGraphic::BossSy1000 => include_str!("../assets/hardware/pedals/boss_sy1000.svg"),
            SynthHardwareGraphic::BossGm800 => include_str!("../assets/hardware/pedals/boss_gm800.svg"),
            SynthHardwareGraphic::YamahaG10c => include_str!("../assets/hardware/pedals/yamaha_g10c.svg"),
            SynthHardwareGraphic::CasioPg380 => include_str!("../assets/hardware/pedals/casio_pg380.svg"),
            SynthHardwareGraphic::CasioDg20 => include_str!("../assets/hardware/pedals/casio_dg20.svg"),
            SynthHardwareGraphic::KorgZ3 => include_str!("../assets/hardware/pedals/korg_z3.svg"),
            SynthHardwareGraphic::AxonAx100 => include_str!("../assets/hardware/pedals/axon_ax100.svg"),
            SynthHardwareGraphic::Boss500Series => include_str!("../assets/hardware/pedals/boss_500_series.svg"),
            SynthHardwareGraphic::BossGt1000 => include_str!("../assets/hardware/pedals/boss_gt1000.svg"),
            SynthHardwareGraphic::BossEs8 => include_str!("../assets/hardware/pedals/boss_es8.svg"),
            SynthHardwareGraphic::StrymonTimeline => include_str!("../assets/hardware/pedals/strymon_timeline.svg"),
            SynthHardwareGraphic::StrymonNightSky => include_str!("../assets/hardware/pedals/strymon_nightsky.svg"),
            SynthHardwareGraphic::EventideH90 => include_str!("../assets/hardware/pedals/eventide_h90.svg"),
            SynthHardwareGraphic::ChaseBlissMood => include_str!("../assets/hardware/pedals/chase_bliss_mood.svg"),
            SynthHardwareGraphic::Line6HxStomp => include_str!("../assets/hardware/pedals/line6_hx_stomp.svg"),
            SynthHardwareGraphic::Line6HelixFloor => include_str!("../assets/hardware/pedals/line6_helix_floor.svg"),
            SynthHardwareGraphic::MerisLvx => include_str!("../assets/hardware/pedals/meris_lvx.svg"),
            SynthHardwareGraphic::EmpressZoia => include_str!("../assets/hardware/pedals/empress_zoia.svg"),
            SynthHardwareGraphic::HologramMicrocosm => include_str!("../assets/hardware/pedals/hologram_microcosm.svg"),
            SynthHardwareGraphic::AkaiEwi4000s => include_str!("../assets/hardware/wind/akai_ewi4000s.svg"),
            SynthHardwareGraphic::AkaiEwi5000 => include_str!("../assets/hardware/wind/akai_ewi5000.svg"),
            SynthHardwareGraphic::YamahaWx5 => include_str!("../assets/hardware/wind/yamaha_wx5.svg"),
            SynthHardwareGraphic::YamahaVl70m => include_str!("../assets/hardware/wind/yamaha_vl70m.svg"),
            SynthHardwareGraphic::YamahaYds150 => include_str!("../assets/hardware/wind/yamaha_yds150.svg"),
            SynthHardwareGraphic::RolandAe30Pro => include_str!("../assets/hardware/wind/roland_ae30_pro.svg"),
            SynthHardwareGraphic::CasioDh100 => include_str!("../assets/hardware/wind/casio_dh100.svg"),
            SynthHardwareGraphic::BerglundNuevi => include_str!("../assets/hardware/wind/berglund_nuevi.svg"),
            SynthHardwareGraphic::BerglundNurad => include_str!("../assets/hardware/wind/berglund_nurad.svg"),
            SynthHardwareGraphic::YamahaTenoriOn => include_str!("../assets/hardware/expressive/yamaha_tenori_on.svg"),
            SynthHardwareGraphic::BuchlaThunder => include_str!("../assets/hardware/expressive/buchla_thunder.svg"),
            SynthHardwareGraphic::BuchlaLightning2 => include_str!("../assets/hardware/expressive/buchla_lightning2.svg"),
            SynthHardwareGraphic::HakenContinuum => include_str!("../assets/hardware/expressive/haken_continuum.svg"),
            SynthHardwareGraphic::RogerLinnLinnstrument => include_str!("../assets/hardware/expressive/roger_linn_linnstrument.svg"),
            SynthHardwareGraphic::RoliSeaboard => include_str!("../assets/hardware/expressive/roli_seaboard.svg"),
            SynthHardwareGraphic::SnyderphonicsManta => include_str!("../assets/hardware/expressive/snyderphonics_manta.svg"),
            SynthHardwareGraphic::ExpressiveEOsmose => include_str!("../assets/hardware/expressive/expressive_e_osmose.svg"),
            SynthHardwareGraphic::RolandHandsonic => include_str!("../assets/hardware/expressive/roland_handsonic.svg"),
            SynthHardwareGraphic::RolandOctapad => include_str!("../assets/hardware/expressive/roland_octapad.svg"),
            SynthHardwareGraphic::AlternateModeMalletkat => include_str!("../assets/hardware/expressive/alternate_mode_malletkat.svg"),
            SynthHardwareGraphic::ZendrumZx => include_str!("../assets/hardware/expressive/zendrum_zx.svg"),
            SynthHardwareGraphic::YamahaDtxMulti12 => include_str!("../assets/hardware/expressive/yamaha_dtx_multi12.svg"),
            SynthHardwareGraphic::RolandVAccordion => include_str!("../assets/hardware/expressive/roland_v_accordion.svg"),
            SynthHardwareGraphic::SuzukiOmnichord => include_str!("../assets/hardware/expressive/suzuki_omnichord.svg"),
            SynthHardwareGraphic::EigenlabsEigenharp => include_str!("../assets/hardware/expressive/eigenlabs_eigenharp.svg"),
            SynthHardwareGraphic::YamahaMiburi => include_str!("../assets/hardware/expressive/yamaha_miburi.svg"),
            SynthHardwareGraphic::ArtiphonInstrument1 => include_str!("../assets/hardware/expressive/artiphon_instrument1.svg"),
            SynthHardwareGraphic::MoogTheremini => include_str!("../assets/hardware/expressive/moog_theremini.svg"),
            SynthHardwareGraphic::KorgKaossPad => include_str!("../assets/hardware/expressive/korg_kaoss_pad.svg"),
            SynthHardwareGraphic::RolandPk5a => include_str!("../assets/hardware/expressive/roland_pk5a.svg"),
            SynthHardwareGraphic::KeithMcMillen12Step => include_str!("../assets/hardware/expressive/keith_mcmillen_12step.svg"),
            SynthHardwareGraphic::YamahaKx5 => include_str!("../assets/hardware/expressive/yamaha_kx5.svg"),
            SynthHardwareGraphic::YamahaShs10 => include_str!("../assets/hardware/expressive/yamaha_shs10.svg"),
            SynthHardwareGraphic::RolandAxEdge => include_str!("../assets/hardware/expressive/roland_ax_edge.svg"),
            SynthHardwareGraphic::KorgRk100s => include_str!("../assets/hardware/expressive/korg_rk100s.svg"),
            SynthHardwareGraphic::EventideH3000 => include_str!("../assets/hardware/rack_fx/eventide_h3000.svg"),
            SynthHardwareGraphic::LexiconPcm90 => include_str!("../assets/hardware/rack_fx/lexicon_pcm90.svg"),
            SynthHardwareGraphic::TcElectronic2290 => include_str!("../assets/hardware/rack_fx/tc_electronic_2290.svg"),
            SynthHardwareGraphic::Yamaha03D => include_str!("../assets/hardware/mixers/yamaha_03d.svg"),
            SynthHardwareGraphic::Yamaha01V96 => include_str!("../assets/hardware/mixers/yamaha_01v96.svg"),
            SynthHardwareGraphic::Yamaha02R => include_str!("../assets/hardware/mixers/yamaha_02r.svg"),
            SynthHardwareGraphic::Yamaha02R96 => include_str!("../assets/hardware/mixers/yamaha_02r96.svg"),
            SynthHardwareGraphic::YamahaDm1000 => include_str!("../assets/hardware/mixers/yamaha_dm1000.svg"),
            SynthHardwareGraphic::YamahaDm2000 => include_str!("../assets/hardware/mixers/yamaha_dm2000.svg"),
            SynthHardwareGraphic::TascamTmD1000 => include_str!("../assets/hardware/mixers/tascam_tm_d1000.svg"),
            SynthHardwareGraphic::TascamTmD4000 => include_str!("../assets/hardware/mixers/tascam_tm_d4000.svg"),
            SynthHardwareGraphic::TascamDm24 => include_str!("../assets/hardware/mixers/tascam_dm24.svg"),
            SynthHardwareGraphic::TascamDm3200 => include_str!("../assets/hardware/mixers/tascam_dm3200.svg"),
            SynthHardwareGraphic::TascamDm4800 => include_str!("../assets/hardware/mixers/tascam_dm4800.svg"),
            SynthHardwareGraphic::TascamTmD8000 => include_str!("../assets/hardware/mixers/tascam_tm_d8000.svg"),
            SynthHardwareGraphic::RolandVm3100 => include_str!("../assets/hardware/mixers/roland_vm3100.svg"),
            SynthHardwareGraphic::RolandVmC7100 => include_str!("../assets/hardware/mixers/roland_vm_c7100.svg"),
            SynthHardwareGraphic::RolandVmC7200 => include_str!("../assets/hardware/mixers/roland_vm_c7200.svg"),
            SynthHardwareGraphic::RolandVs1680 => include_str!("../assets/hardware/mixers/roland_vs1680.svg"),
            SynthHardwareGraphic::RolandVs2480 => include_str!("../assets/hardware/mixers/roland_vs2480.svg"),
            SynthHardwareGraphic::RolandM480 => include_str!("../assets/hardware/mixers/roland_m480.svg"),
            SynthHardwareGraphic::MackieD8b => include_str!("../assets/hardware/mixers/mackie_d8b.svg"),
            SynthHardwareGraphic::MackieDxb => include_str!("../assets/hardware/mixers/mackie_dxb.svg"),
            SynthHardwareGraphic::MackieTt24 => include_str!("../assets/hardware/mixers/mackie_tt24.svg"),
            SynthHardwareGraphic::PanasonicWrDa7 => include_str!("../assets/hardware/mixers/panasonic_wr_da7.svg"),
            SynthHardwareGraphic::BehringerX32 => include_str!("../assets/hardware/mixers/behringer_x32.svg"),
            SynthHardwareGraphic::GenericKeyboard => include_str!("../assets/hardware/synths/generic_keyboard.svg"),
        }
    }

    /// Renders this hardware graphic sized to `width` × `height`.
    pub fn to_svg(&self, width: u32, height: u32) -> String {
        Self::size_svg(self.raw_svg(), width, height)
    }

    /// Optional runtime override: if a `devices/<mfg>/<model>/icon.svg` exists on disk,
    /// loads and sizes it; otherwise falls back to the built-in embedded graphic.
    pub fn to_svg_with_dir(&self, device_dir: Option<&Path>, width: u32, height: u32) -> String {
        if let Some(dir) = device_dir {
            let candidate = dir.join("icon.svg");
            if let Ok(custom_svg) = std::fs::read_to_string(candidate) {
                return Self::size_svg(&custom_svg, width, height);
            }
        }
        self.to_svg(width, height)
    }

    fn size_svg(svg: &str, width: u32, height: u32) -> String {
        let replacement = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 180 72" width="{width}" height="{height}" style="display: block; shape-rendering: geometricPrecision;">"#
        );
        svg.replacen(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 180 72">"#,
            &replacement,
            1,
        )
    }

    /// Automatically maps any hardware device model and manufacturer to its authentic
    /// real-life graphic via the unified declarative `HardwareRegistry`.
    pub fn for_model(manufacturer: &str, model: &str) -> Self {
        HardwareRegistry::resolve(manufacturer, model, "").graphic
    }

    /// Resolves the highest-fidelity SVG for a specific `(manufacturer, model)`:
    /// 1. Uses a dedicated per-device `devices/<mfg>/<model>/icon.svg` embedded at compile time
    ///    by `build.rs` when available.
    /// 2. Falls back cleanly to the matched `SynthHardwareGraphic` from `HardwareRegistry`.
    pub fn svg_for_device(manufacturer: &str, model: &str, width: u32, height: u32) -> String {
        if let Some(raw) = generated_device_icons::lookup_custom_device_icon(manufacturer, model) {
            return Self::size_svg(raw, width, height);
        }
        Self::for_model(manufacturer, model).to_svg(width, height)
    }

    /// Returns `true` if a dedicated per-device `devices/<mfg>/<model>/icon.svg` exists.
    pub fn has_custom_device_icon(manufacturer: &str, model: &str) -> bool {
        generated_device_icons::lookup_custom_device_icon(manufacturer, model).is_some()
    }

    /// Total number of dedicated per-device `devices/<mfg>/<model>/icon.svg` files embedded.
    pub fn custom_device_icon_count() -> usize {
        generated_device_icons::CUSTOM_DEVICE_ICON_COUNT
    }
}
