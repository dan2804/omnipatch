use serde::{Deserialize, Serialize};

/// High-contrast, minimalist Windows 8 Metro vector glyph types for synthesizers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SynthGlyph {
    /// Full-size keyboard synthesizer (e.g. Juno-106, DX7, Prophet-5)
    Keyboard,
    /// Compact lead/bass keyboard (e.g. Minimoog, Subsequent 37, Bass Station)
    CompactLead,
    /// 1U / 2U rackmount sound module with rack ears and center LCD (e.g. Orbit-3, Proteus, JV-1080)
    RackModule,
    /// Rhythm composer or sampling drum machine with pads (e.g. TR-808, TR-909, MPC3000, RZ-1)
    DrumMachine,
    /// Semi-modular laboratory synth with patchbay jacks (e.g. MS-20, ARP 2600)
    ModularPatchbay,
    /// Digital FM operator network algorithm diagram (e.g. Yamaha DX7, TX81Z)
    FmAlgorithm,
    /// Vector joystick controller (e.g. Korg Wavestation, Prophet VS)
    VectorJoystick,
    /// Classic silver bassline computer (e.g. Roland TB-303)
    BassComputer,
}

impl SynthGlyph {
    /// Returns a self-contained, clean SVG vector string for this glyph
    pub fn to_svg(&self, size_px: u32, color_hex: &str) -> String {
        let path_content = match self {
            SynthGlyph::Keyboard => r#"
              <!-- 61-Key Synth Silhouette -->
              <rect x="4" y="10" width="56" height="32" rx="0" fill="none" stroke="currentColor" stroke-width="2.5" />
              <!-- Control Panel Division -->
              <line x1="4" y1="24" x2="60" y2="24" stroke="currentColor" stroke-width="2" />
              <!-- Panel Knobs / Sliders ticks -->
              <line x1="10" y1="17" x2="16" y2="17" stroke="currentColor" stroke-width="2" />
              <line x1="22" y1="17" x2="28" y2="17" stroke="currentColor" stroke-width="2" />
              <rect x="34" y="14" width="12" height="6" fill="currentColor" />
              <circle cx="52" cy="17" r="2.5" fill="currentColor" />
              <!-- Keyboard White & Black Keys -->
              <line x1="12" y1="24" x2="12" y2="42" stroke="currentColor" stroke-width="1.5" />
              <line x1="20" y1="24" x2="20" y2="42" stroke="currentColor" stroke-width="1.5" />
              <line x1="28" y1="24" x2="28" y2="42" stroke="currentColor" stroke-width="1.5" />
              <line x1="36" y1="24" x2="36" y2="42" stroke="currentColor" stroke-width="1.5" />
              <line x1="44" y1="24" x2="44" y2="42" stroke="currentColor" stroke-width="1.5" />
              <line x1="52" y1="24" x2="52" y2="42" stroke="currentColor" stroke-width="1.5" />
              <!-- Black Key Blocks -->
              <rect x="10" y="24" width="4" height="11" fill="currentColor" />
              <rect x="18" y="24" width="4" height="11" fill="currentColor" />
              <rect x="34" y="24" width="4" height="11" fill="currentColor" />
              <rect x="42" y="24" width="4" height="11" fill="currentColor" />
              <rect x="50" y="24" width="4" height="11" fill="currentColor" />
            "#,
            SynthGlyph::CompactLead => r#"
              <!-- Angled Compact Lead / Monosynth -->
              <polygon points="6,38 12,12 56,12 58,38" fill="none" stroke="currentColor" stroke-width="2.5" />
              <line x1="10" y1="24" x2="57" y2="24" stroke="currentColor" stroke-width="2" />
              <circle cx="20" cy="18" r="3" fill="currentColor" />
              <circle cx="32" cy="18" r="3" fill="currentColor" />
              <circle cx="44" cy="18" r="3" fill="currentColor" />
              <!-- Keys -->
              <line x1="22" y1="24" x2="20" y2="38" stroke="currentColor" stroke-width="1.5" />
              <line x1="34" y1="24" x2="34" y2="38" stroke="currentColor" stroke-width="1.5" />
              <line x1="46" y1="24" x2="48" y2="38" stroke="currentColor" stroke-width="1.5" />
            "#,
            SynthGlyph::RackModule => r#"
              <!-- 1U/2U Rackmount Module with Rack Ears -->
              <rect x="2" y="16" width="60" height="20" rx="0" fill="none" stroke="currentColor" stroke-width="2.5" />
              <!-- Rack Ear Mounting Screws -->
              <line x1="7" y1="16" x2="7" y2="36" stroke="currentColor" stroke-width="2" />
              <line x1="57" y1="16" x2="57" y2="36" stroke="currentColor" stroke-width="2" />
              <circle cx="4.5" cy="21" r="1.5" fill="currentColor" />
              <circle cx="4.5" cy="31" r="1.5" fill="currentColor" />
              <circle cx="59.5" cy="21" r="1.5" fill="currentColor" />
              <circle cx="59.5" cy="31" r="1.5" fill="currentColor" />
              <!-- Center LCD Screen -->
              <rect x="20" y="20" width="24" height="12" fill="currentColor" />
              <!-- Rotary Encoders -->
              <circle cx="13" cy="26" r="3" fill="none" stroke="currentColor" stroke-width="2" />
              <circle cx="50" cy="26" r="3" fill="none" stroke="currentColor" stroke-width="2" />
            "#,
            SynthGlyph::DrumMachine => r#"
              <!-- 16-Step Rhythm Composer / MPC Pad Grid -->
              <rect x="4" y="8" width="56" height="36" rx="0" fill="none" stroke="currentColor" stroke-width="2.5" />
              <rect x="10" y="13" width="18" height="8" fill="currentColor" />
              <!-- 4x3 Velocity Pads Grid -->
              <rect x="34" y="13" width="6" height="5" fill="none" stroke="currentColor" stroke-width="1.5" />
              <rect x="43" y="13" width="6" height="5" fill="none" stroke="currentColor" stroke-width="1.5" />
              <rect x="52" y="13" width="6" height="5" fill="none" stroke="currentColor" stroke-width="1.5" />
              <rect x="34" y="21" width="6" height="5" fill="none" stroke="currentColor" stroke-width="1.5" />
              <rect x="43" y="21" width="6" height="5" fill="none" stroke="currentColor" stroke-width="1.5" />
              <rect x="52" y="21" width="6" height="5" fill="none" stroke="currentColor" stroke-width="1.5" />
              <!-- 16-Step Button Row across bottom -->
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
              <!-- Semi-Modular Patchbay with Patch Cables -->
              <rect x="6" y="8" width="52" height="36" rx="0" fill="none" stroke="currentColor" stroke-width="2.5" />
              <line x1="6" y1="22" x2="58" y2="22" stroke="currentColor" stroke-width="2" />
              <!-- Top Controls -->
              <circle cx="16" cy="15" r="3" fill="currentColor" />
              <circle cx="28" cy="15" r="3" fill="currentColor" />
              <circle cx="40" cy="15" r="3" fill="currentColor" />
              <circle cx="50" cy="15" r="2.5" fill="none" stroke="currentColor" stroke-width="1.5" />
              <!-- Bottom Patchbay Grid -->
              <circle cx="14" cy="28" r="2" fill="currentColor" />
              <circle cx="24" cy="28" r="2" fill="currentColor" />
              <circle cx="34" cy="28" r="2" fill="currentColor" />
              <circle cx="44" cy="28" r="2" fill="currentColor" />
              <circle cx="14" cy="36" r="2" fill="currentColor" />
              <circle cx="24" cy="36" r="2" fill="currentColor" />
              <circle cx="34" cy="36" r="2" fill="currentColor" />
              <circle cx="44" cy="36" r="2" fill="currentColor" />
              <!-- Patch Cable Arch -->
              <path d="M 14,28 Q 24,44 34,28" fill="none" stroke="currentColor" stroke-width="2" />
            "#,
            SynthGlyph::FmAlgorithm => r#"
              <!-- Digital 6-Operator FM Network Diagram -->
              <!-- Carrier Blocks -->
              <rect x="8" y="32" width="12" height="10" fill="none" stroke="currentColor" stroke-width="2" />
              <rect x="26" y="32" width="12" height="10" fill="none" stroke="currentColor" stroke-width="2" />
              <rect x="44" y="32" width="12" height="10" fill="none" stroke="currentColor" stroke-width="2" />
              <!-- Modulator Blocks -->
              <rect x="8" y="12" width="12" height="10" fill="currentColor" />
              <rect x="26" y="12" width="12" height="10" fill="currentColor" />
              <rect x="44" y="12" width="12" height="10" fill="currentColor" />
              <!-- Modulation Routing Lines -->
              <line x1="14" y1="22" x2="14" y2="32" stroke="currentColor" stroke-width="2" />
              <line x1="32" y1="22" x2="32" y2="32" stroke="currentColor" stroke-width="2" />
              <line x1="50" y1="22" x2="50" y2="32" stroke="currentColor" stroke-width="2" />
              <line x1="14" y1="42" x2="50" y2="42" stroke="currentColor" stroke-width="2" />
            "#,
            SynthGlyph::VectorJoystick => r#"
              <!-- 2D Vector Crosshair Diamond with Center Joystick -->
              <polygon points="32,6 56,26 32,46 8,26" fill="none" stroke="currentColor" stroke-width="2" />
              <!-- Crosshair Lines -->
              <line x1="32" y1="6" x2="32" y2="46" stroke="currentColor" stroke-width="1.5" stroke-dasharray="2,2" />
              <line x1="8" y1="26" x2="56" y2="26" stroke="currentColor" stroke-width="1.5" stroke-dasharray="2,2" />
              <!-- Center Vector Point -->
              <circle cx="36" cy="22" r="4.5" fill="currentColor" />
              <!-- 4 Vector Corners (A, B, C, D) -->
              <rect x="30" y="4" width="4" height="4" fill="currentColor" />
              <rect x="54" y="24" width="4" height="4" fill="currentColor" />
              <rect x="30" y="44" width="4" height="4" fill="currentColor" />
              <rect x="6" y="24" width="4" height="4" fill="currentColor" />
            "#,
            SynthGlyph::BassComputer => r#"
              <!-- TB-303 Silver Bassline Box -->
              <rect x="6" y="12" width="52" height="28" rx="0" fill="none" stroke="currentColor" stroke-width="2.5" />
              <rect x="12" y="17" width="10" height="7" fill="currentColor" />
              <circle cx="30" cy="20" r="3" fill="currentColor" />
              <circle cx="42" cy="20" r="3" fill="currentColor" />
              <circle cx="50" cy="20" r="3" fill="currentColor" />
              <!-- Bottom Keyboard Pattern Buttons -->
              <line x1="6" y1="28" x2="58" y2="28" stroke="currentColor" stroke-width="2" />
              <circle cx="14" cy="33" r="2" fill="currentColor" />
              <circle cx="22" cy="33" r="2" fill="currentColor" />
              <circle cx="30" cy="33" r="2" fill="currentColor" />
              <circle cx="38" cy="33" r="2" fill="currentColor" />
              <circle cx="46" cy="33" r="2" fill="currentColor" />
            "#,
        };

        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 64 52" style="color: {color}; display: inline-block; vertical-align: middle;">{paths}</svg>"#,
            size = size_px,
            color = color_hex,
            paths = path_content
        )
    }

    /// Automatically maps a synthesizer model and manufacturer to its authentic Metro vector glyph
    pub fn for_model(manufacturer: &str, model: &str) -> Self {
        let _mfg = manufacturer.to_lowercase();
        let mdl = model.to_lowercase();

        if mdl.contains("303") {
            return SynthGlyph::BassComputer;
        }

        if mdl.contains("808") || mdl.contains("909") || mdl.contains("rz-1") || mdl.contains("rz1") || mdl.contains("mpc") || mdl.contains("drum") {
            return SynthGlyph::DrumMachine;
        }

        if mdl.contains("dx7") || mdl.contains("tx81z") || mdl.contains("fm") {
            return SynthGlyph::FmAlgorithm;
        }

        if mdl.contains("wavestation") || mdl.contains("vector") || mdl.contains("prophet vs") {
            return SynthGlyph::VectorJoystick;
        }

        if mdl.contains("ms-20") || mdl.contains("ms20") || mdl.contains("modular") || mdl.contains("2600") {
            return SynthGlyph::ModularPatchbay;
        }

        if mdl.contains("orbit") || mdl.contains("proteus") || mdl.contains("planet phatt") || mdl.contains("jv-1080") || mdl.contains("jv-2080") || mdl.contains("m1r") || mdl.contains("rack") {
            return SynthGlyph::RackModule;
        }

        if mdl.contains("minimoog") || mdl.contains("subsequent") || mdl.contains("sub 37") || mdl.contains("bass station") || mdl.contains("pro-one") {
            return SynthGlyph::CompactLead;
        }

        // Default: Full 61-Key Synthesizer
        SynthGlyph::Keyboard
    }
}


/// Authentic Real-Life Synthesizer Hardware Vector Illustrations in Windows 8 Metro Style.
/// Features meticulous, true-to-life chassis outlines, knob arrays, pinstripes,
/// 7-segment displays, patchbays, and keybed layouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SynthHardwareGraphic {
    /// Roland Juno-106 (Dark blue-slate chassis, bender block, red/blue pinstripes, white sliders, rainbow badge)
    RolandJuno106,
    /// Roland TB-303 (Silver plastic box, 6 knurled knobs, tempo LED, 1-octave microswitch keyboard)
    RolandTb303,
    /// Roland TR-808 (Charcoal chassis, orange logo, 11 instrument strips, 16 red/orange/yellow/white step keys)
    RolandTr808,
    /// Yamaha DX7-II (Graphite green chassis, 32-algorithm printed matrix chart, backlit LCD, teal/lilac membrane switches)
    YamahaDx7,
    /// Korg MS-20 (Upright angled black console, dual VCO/VCF knobs, massive 35-jack patchbay matrix with routing arrows)
    KorgMs20,
    /// Sequential Circuits Prophet-5 (Solid American walnut end-cheeks & lip, brushed black panel, red 7-seg display, fluted knobs)
    SequentialProphet5,
    /// Moog Subsequent 37 / Minimoog (Tilted walnut wood end-bells, massive central Moog ladder filter cutoff knob, glowing pitch wheels)
    MoogSubsequent37,
    /// Clavia Nord Lead 2X (Fire-engine red chassis, carved wood pitch stick & pumice stone wheel, 4-row knob matrix)
    ClaviaNordLead,
    /// Casio RZ-1 (1980s sampling rhythm composer with 4 sampling faders, peak LEDs, and 12 rubber drum pads)
    CasioRz1,
    /// Ensoniq Fizmo (Cosmic metallic purple chassis, 5 neon orange/green F-I-Z-M-O knobs with LED rings, Transwave diamond)
    EnsoniqFizmo,
    /// E-MU Orbit-3 / XL-1 (19-inch 1U rack unit with rack ears, screws, acid yellow faceplate, 4 knobs, center LCD)
    EmuOrbit3,
    /// Waldorf Blofeld (Bauhaus polar white metal desktop wedge, 7 milled aluminum endless encoders, OLED graphic display)
    WaldorfBlofeld,
    /// Generic Full-Size Keyboard Synth
    GenericKeyboard,
}

impl SynthHardwareGraphic {
    /// Returns the display name of this hardware illustration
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
            SynthHardwareGraphic::GenericKeyboard => "Synthesizer Workstation",
        }
    }

    /// Renders an authentic, full-color real-life Metro vector graphic as an SVG string
    pub fn to_svg(&self, width: u32, height: u32) -> String {
        let inner = match self {
            SynthHardwareGraphic::RolandJuno106 => r###"<!-- Roland Juno-106 Real Life Metro Illustration -->
  <rect x="4" y="8" width="172" height="54" fill="#22252c" stroke="#111215" stroke-width="1.5" />
  <rect x="4" y="8" width="24" height="54" fill="#18191f" stroke="#111215" stroke-width="1" />
  <line x1="16" y1="26" x2="16" y2="54" stroke="#090a0c" stroke-width="2" />
  <rect x="13" y="36" width="6" height="12" fill="#e2e8f0" />
  <rect x="8" y="16" width="5" height="3" fill="#94a3b8" />
  <circle cx="20" cy="17.5" r="2.5" fill="#ef4444" />
  <rect x="142" y="12" width="4" height="3" fill="#ff5500" />
  <rect x="146" y="12" width="4" height="3" fill="#ffcc00" />
  <rect x="150" y="12" width="4" height="3" fill="#00aa00" />
  <rect x="154" y="12" width="4" height="3" fill="#0078d7" />
  <rect x="158" y="12" width="4" height="3" fill="#8a2be2" />
  <text x="102" y="15" fill="#ffffff" font-size="4.5" font-family="sans-serif" font-weight="bold">Roland JUNO-106</text>
  <line x1="32" y1="19" x2="60" y2="19" stroke="#ff5500" stroke-width="1.5" />
  <line x1="36" y1="22" x2="36" y2="32" stroke="#000" stroke-width="1" /><rect x="35" y="24" width="2" height="4" fill="#ffffff" />
  <line x1="42" y1="22" x2="42" y2="32" stroke="#000" stroke-width="1" /><rect x="41" y="27" width="2" height="4" fill="#ffffff" />
  <line x1="48" y1="22" x2="48" y2="32" stroke="#000" stroke-width="1" /><rect x="47" y="25" width="2" height="4" fill="#ffffff" />
  <line x1="54" y1="22" x2="54" y2="32" stroke="#000" stroke-width="1" /><rect x="53" y="28" width="2" height="4" fill="#ffffff" />
  <rect x="63" y="24" width="5" height="4" fill="#38bdf8" />
  <line x1="72" y1="19" x2="100" y2="19" stroke="#0078d7" stroke-width="1.5" />
  <line x1="76" y1="22" x2="76" y2="32" stroke="#000" stroke-width="1" /><rect x="75" y="23" width="2" height="4" fill="#ffffff" />
  <line x1="82" y1="22" x2="82" y2="32" stroke="#000" stroke-width="1" /><rect x="81" y="26" width="2" height="4" fill="#ffffff" />
  <line x1="88" y1="22" x2="88" y2="32" stroke="#000" stroke-width="1" /><rect x="87" y="24" width="2" height="4" fill="#ffffff" />
  <line x1="94" y1="22" x2="94" y2="32" stroke="#000" stroke-width="1" /><rect x="93" y="28" width="2" height="4" fill="#ffffff" />
  <line x1="104" y1="19" x2="132" y2="19" stroke="#f59e0b" stroke-width="1.5" />
  <line x1="108" y1="22" x2="108" y2="32" stroke="#000" stroke-width="1" /><rect x="107" y="29" width="2" height="4" fill="#ffffff" />
  <line x1="114" y1="22" x2="114" y2="32" stroke="#000" stroke-width="1" /><rect x="113" y="25" width="2" height="4" fill="#ffffff" />
  <line x1="120" y1="22" x2="120" y2="32" stroke="#000" stroke-width="1" /><rect x="119" y="23" width="2" height="4" fill="#ffffff" />
  <line x1="126" y1="22" x2="126" y2="32" stroke="#000" stroke-width="1" /><rect x="125" y="27" width="2" height="4" fill="#ffffff" />
  <rect x="136" y="22" width="7" height="5" fill="#1e293b" stroke="#eab308" stroke-width="1" />
  <rect x="145" y="22" width="7" height="5" fill="#eab308" />
  <rect x="156" y="21" width="12" height="8" fill="#000000" />
  <text x="158" y="27" fill="#ef4444" font-size="6" font-family="monospace" font-weight="bold">11</text>
  <rect x="28" y="36" width="148" height="26" fill="#ffffff" stroke="#000" stroke-width="0.5" />
  <line x1="34" y1="36" x2="34" y2="62" stroke="#cbd5e1" stroke-width="0.7" /><line x1="40" y1="36" x2="40" y2="62" stroke="#cbd5e1" stroke-width="0.7" />
  <line x1="46" y1="36" x2="46" y2="62" stroke="#cbd5e1" stroke-width="0.7" /><line x1="52" y1="36" x2="52" y2="62" stroke="#cbd5e1" stroke-width="0.7" />
  <line x1="58" y1="36" x2="58" y2="62" stroke="#cbd5e1" stroke-width="0.7" /><line x1="64" y1="36" x2="64" y2="62" stroke="#cbd5e1" stroke-width="0.7" />
  <line x1="70" y1="36" x2="70" y2="62" stroke="#cbd5e1" stroke-width="0.7" /><line x1="76" y1="36" x2="76" y2="62" stroke="#cbd5e1" stroke-width="0.7" />
  <line x1="82" y1="36" x2="82" y2="62" stroke="#cbd5e1" stroke-width="0.7" /><line x1="88" y1="36" x2="88" y2="62" stroke="#cbd5e1" stroke-width="0.7" />
  <line x1="94" y1="36" x2="94" y2="62" stroke="#cbd5e1" stroke-width="0.7" /><line x1="100" y1="36" x2="100" y2="62" stroke="#cbd5e1" stroke-width="0.7" />
  <line x1="106" y1="36" x2="106" y2="62" stroke="#cbd5e1" stroke-width="0.7" /><line x1="112" y1="36" x2="112" y2="62" stroke="#cbd5e1" stroke-width="0.7" />
  <line x1="118" y1="36" x2="118" y2="62" stroke="#cbd5e1" stroke-width="0.7" /><line x1="124" y1="36" x2="124" y2="62" stroke="#cbd5e1" stroke-width="0.7" />
  <line x1="130" y1="36" x2="130" y2="62" stroke="#cbd5e1" stroke-width="0.7" /><line x1="136" y1="36" x2="136" y2="62" stroke="#cbd5e1" stroke-width="0.7" />
  <line x1="142" y1="36" x2="142" y2="62" stroke="#cbd5e1" stroke-width="0.7" /><line x1="148" y1="36" x2="148" y2="62" stroke="#cbd5e1" stroke-width="0.7" />
  <line x1="154" y1="36" x2="154" y2="62" stroke="#cbd5e1" stroke-width="0.7" /><line x1="160" y1="36" x2="160" y2="62" stroke="#cbd5e1" stroke-width="0.7" />
  <line x1="166" y1="36" x2="166" y2="62" stroke="#cbd5e1" stroke-width="0.7" /><line x1="172" y1="36" x2="172" y2="62" stroke="#cbd5e1" stroke-width="0.7" />
  <rect x="31" y="36" width="3.5" height="15" fill="#0f172a" /><rect x="37" y="36" width="3.5" height="15" fill="#0f172a" />
  <rect x="49" y="36" width="3.5" height="15" fill="#0f172a" /><rect x="55" y="36" width="3.5" height="15" fill="#0f172a" /><rect x="61" y="36" width="3.5" height="15" fill="#0f172a" />
  <rect x="73" y="36" width="3.5" height="15" fill="#0f172a" /><rect x="79" y="36" width="3.5" height="15" fill="#0f172a" />
  <rect x="91" y="36" width="3.5" height="15" fill="#0f172a" /><rect x="97" y="36" width="3.5" height="15" fill="#0f172a" /><rect x="103" y="36" width="3.5" height="15" fill="#0f172a" />
  <rect x="115" y="36" width="3.5" height="15" fill="#0f172a" /><rect x="121" y="36" width="3.5" height="15" fill="#0f172a" />
  <rect x="133" y="36" width="3.5" height="15" fill="#0f172a" /><rect x="139" y="36" width="3.5" height="15" fill="#0f172a" /><rect x="145" y="36" width="3.5" height="15" fill="#0f172a" />
  <rect x="157" y="36" width="3.5" height="15" fill="#0f172a" /><rect x="163" y="36" width="3.5" height="15" fill="#0f172a" /><rect x="169" y="36" width="3.5" height="15" fill="#0f172a" />"###,
            SynthHardwareGraphic::RolandTb303 => r###"<!-- Roland TB-303 Real Life Metro Illustration -->
  <rect x="6" y="6" width="168" height="68" fill="#cbd5e1" stroke="#475569" stroke-width="2" />
  <rect x="12" y="10" width="156" height="28" fill="#94a3b8" stroke="#64748b" stroke-width="1" />
  <circle cx="24" cy="22" r="7" fill="#e2e8f0" stroke="#334155" stroke-width="1.5" />
  <line x1="24" y1="22" x2="28" y2="18" stroke="#0f172a" stroke-width="2" />
  <circle cx="46" cy="22" r="5.5" fill="#e2e8f0" stroke="#334155" stroke-width="1" /><line x1="46" y1="22" x2="49" y2="19" stroke="#000" stroke-width="1.5" />
  <circle cx="62" cy="22" r="5.5" fill="#e2e8f0" stroke="#334155" stroke-width="1" /><line x1="62" y1="22" x2="65" y2="19" stroke="#000" stroke-width="1.5" />
  <circle cx="78" cy="22" r="5.5" fill="#e2e8f0" stroke="#334155" stroke-width="1" /><line x1="78" y1="22" x2="81" y2="19" stroke="#000" stroke-width="1.5" />
  <circle cx="94" cy="22" r="5.5" fill="#e2e8f0" stroke="#334155" stroke-width="1" /><line x1="94" y1="22" x2="97" y2="19" stroke="#000" stroke-width="1.5" />
  <circle cx="110" cy="22" r="5.5" fill="#e2e8f0" stroke="#334155" stroke-width="1" /><line x1="110" y1="22" x2="113" y2="19" stroke="#000" stroke-width="1.5" />
  <circle cx="126" cy="22" r="5.5" fill="#e2e8f0" stroke="#334155" stroke-width="1" /><line x1="126" y1="22" x2="129" y2="19" stroke="#000" stroke-width="1.5" />
  <circle cx="152" cy="22" r="7" fill="#334155" stroke="#0f172a" stroke-width="1.5" />
  <circle cx="24" cy="33" r="2" fill="#ef4444" />
  <text x="40" y="34" fill="#0f172a" font-size="4.5" font-family="sans-serif" font-weight="bold">Roland</text>
  <text x="60" y="34" fill="#0f172a" font-size="4" font-family="sans-serif">TB-303</text>
  <text x="80" y="34" fill="#dc2626" font-size="4.5" font-family="sans-serif" font-weight="bold">Bass Line</text>
  <rect x="12" y="42" width="156" height="28" fill="#334155" />
  <rect x="18" y="54" width="8" height="12" fill="#f8fafc" stroke="#000" /><text x="20" y="63" fill="#000" font-size="3" font-weight="bold">C</text>
  <rect x="28" y="54" width="8" height="12" fill="#f8fafc" stroke="#000" /><text x="30" y="63" fill="#000" font-size="3" font-weight="bold">D</text>
  <rect x="38" y="54" width="8" height="12" fill="#f8fafc" stroke="#000" /><text x="40" y="63" fill="#000" font-size="3" font-weight="bold">E</text>
  <rect x="48" y="54" width="8" height="12" fill="#f8fafc" stroke="#000" /><text x="50" y="63" fill="#000" font-size="3" font-weight="bold">F</text>
  <rect x="58" y="54" width="8" height="12" fill="#f8fafc" stroke="#000" /><text x="60" y="63" fill="#000" font-size="3" font-weight="bold">G</text>
  <rect x="68" y="54" width="8" height="12" fill="#f8fafc" stroke="#000" /><text x="70" y="63" fill="#000" font-size="3" font-weight="bold">A</text>
  <rect x="78" y="54" width="8" height="12" fill="#f8fafc" stroke="#000" /><text x="80" y="63" fill="#000" font-size="3" font-weight="bold">B</text>
  <rect x="88" y="54" width="8" height="12" fill="#f8fafc" stroke="#000" /><text x="90" y="63" fill="#000" font-size="3" font-weight="bold">C'</text>
  <rect x="23" y="45" width="7" height="8" fill="#0f172a" stroke="#64748b" /><rect x="33" y="45" width="7" height="8" fill="#0f172a" stroke="#64748b" />
  <rect x="53" y="45" width="7" height="8" fill="#0f172a" stroke="#64748b" /><rect x="63" y="45" width="7" height="8" fill="#0f172a" stroke="#64748b" /><rect x="73" y="45" width="7" height="8" fill="#0f172a" stroke="#64748b" />
  <rect x="104" y="46" width="9" height="10" fill="#64748b" /><circle cx="108.5" cy="59" r="1.5" fill="#ef4444" />
  <rect x="116" y="46" width="9" height="10" fill="#64748b" /><circle cx="120.5" cy="59" r="1.5" fill="#ef4444" />
  <rect x="128" y="46" width="12" height="10" fill="#94a3b8" /><text x="130" y="53" fill="#000" font-size="3" font-weight="bold">ACC</text>
  <rect x="143" y="46" width="12" height="10" fill="#94a3b8" /><text x="145" y="53" fill="#000" font-size="3" font-weight="bold">SLIDE</text>"###,
            SynthHardwareGraphic::RolandTr808 => r###"<!-- Roland TR-808 Real Life Metro Illustration -->
  <rect x="6" y="6" width="168" height="72" fill="#292524" stroke="#0c0a09" stroke-width="2" />
  <text x="12" y="16" fill="#f97316" font-size="6.5" font-family="sans-serif" font-weight="900">Roland TR-808</text>
  <text x="72" y="16" fill="#ffffff" font-size="4.5" font-family="sans-serif" font-weight="bold">Rhythm Composer</text>
  <circle cx="24" cy="34" r="8.5" fill="#78716c" stroke="#44403c" stroke-width="1.5" />
  <line x1="24" y1="34" x2="28" y2="30" stroke="#f97316" stroke-width="2" />
  <text x="16" y="47" fill="#a8a29e" font-size="3" font-family="sans-serif">TEMPO</text>
  <circle cx="44" cy="26" r="3" fill="#ea580c" /><circle cx="44" cy="36" r="2.5" fill="#78716c" />
  <circle cx="55" cy="26" r="3" fill="#ea580c" /><circle cx="55" cy="36" r="2.5" fill="#78716c" />
  <circle cx="66" cy="26" r="3" fill="#ea580c" /><circle cx="66" cy="36" r="2.5" fill="#78716c" />
  <circle cx="77" cy="26" r="3" fill="#ea580c" /><circle cx="77" cy="36" r="2.5" fill="#78716c" />
  <circle cx="88" cy="26" r="3" fill="#ea580c" /><circle cx="88" cy="36" r="2.5" fill="#78716c" />
  <circle cx="99" cy="26" r="3" fill="#ea580c" /><circle cx="99" cy="36" r="2.5" fill="#78716c" />
  <circle cx="110" cy="26" r="3" fill="#ea580c" /><circle cx="110" cy="36" r="2.5" fill="#78716c" />
  <circle cx="121" cy="26" r="3" fill="#ea580c" /><circle cx="121" cy="36" r="2.5" fill="#78716c" />
  <circle cx="132" cy="26" r="3" fill="#ea580c" /><circle cx="132" cy="36" r="2.5" fill="#78716c" />
  <circle cx="143" cy="26" r="3" fill="#ea580c" /><circle cx="143" cy="36" r="2.5" fill="#78716c" />
  <circle cx="154" cy="26" r="3" fill="#ea580c" /><circle cx="154" cy="36" r="2.5" fill="#78716c" />
  <rect x="12" y="54" width="22" height="18" fill="#ea580c" stroke="#9a3412" stroke-width="1.5" />
  <text x="15" y="65" fill="#ffffff" font-size="4.5" font-weight="bold">START</text>
  <rect x="40" y="55" width="6.5" height="16" fill="#dc2626" stroke="#991b1b" /><rect x="48" y="55" width="6.5" height="16" fill="#dc2626" stroke="#991b1b" />
  <rect x="56" y="55" width="6.5" height="16" fill="#dc2626" stroke="#991b1b" /><rect x="64" y="55" width="6.5" height="16" fill="#dc2626" stroke="#991b1b" />
  <rect x="72" y="55" width="6.5" height="16" fill="#ea580c" stroke="#c2410c" /><rect x="80" y="55" width="6.5" height="16" fill="#ea580c" stroke="#c2410c" />
  <rect x="88" y="55" width="6.5" height="16" fill="#ea580c" stroke="#c2410c" /><rect x="96" y="55" width="6.5" height="16" fill="#ea580c" stroke="#c2410c" />
  <rect x="104" y="55" width="6.5" height="16" fill="#eab308" stroke="#ca8a04" /><rect x="112" y="55" width="6.5" height="16" fill="#eab308" stroke="#ca8a04" />
  <rect x="120" y="55" width="6.5" height="16" fill="#eab308" stroke="#ca8a04" /><rect x="128" y="55" width="6.5" height="16" fill="#eab308" stroke="#ca8a04" />
  <rect x="136" y="55" width="6.5" height="16" fill="#f5f5f4" stroke="#d6d3d1" /><rect x="144" y="55" width="6.5" height="16" fill="#f5f5f4" stroke="#d6d3d1" />
  <rect x="152" y="55" width="6.5" height="16" fill="#f5f5f4" stroke="#d6d3d1" /><rect x="160" y="55" width="6.5" height="16" fill="#f5f5f4" stroke="#d6d3d1" />"###,
            SynthHardwareGraphic::YamahaDx7 => r###"<!-- Yamaha DX7 Real Life Metro Illustration -->
  <rect x="4" y="8" width="172" height="54" fill="#141918" stroke="#0a0f0d" stroke-width="1.5" />
  <rect x="8" y="11" width="56" height="23" fill="#0b1210" stroke="#192925" stroke-width="1" />
  <text x="10" y="15" fill="#5eead4" font-size="3.5" font-family="monospace">32 ALGORITHMS</text>
  <rect x="12" y="17" width="3.5" height="3.5" fill="#2dd4bf" /><rect x="18" y="17" width="3.5" height="3.5" fill="#2dd4bf" /><line x1="15.5" y1="19" x2="18" y2="19" stroke="#2dd4bf" stroke-width="0.8" />
  <rect x="26" y="17" width="3.5" height="3.5" fill="#2dd4bf" /><line x1="21.5" y1="19" x2="26" y2="19" stroke="#2dd4bf" stroke-width="0.8" />
  <rect x="35" y="17" width="3.5" height="3.5" fill="#2dd4bf" /><rect x="42" y="17" width="3.5" height="3.5" fill="#2dd4bf" />
  <rect x="12" y="24" width="3.5" height="3.5" fill="#2dd4bf" /><rect x="18" y="24" width="3.5" height="3.5" fill="#2dd4bf" />
  <rect x="26" y="24" width="3.5" height="3.5" fill="#2dd4bf" /><rect x="35" y="24" width="3.5" height="3.5" fill="#2dd4bf" />
  <rect x="68" y="12" width="34" height="12" fill="#052e16" stroke="#14532d" stroke-width="1.5" />
  <text x="70" y="19" fill="#4ade80" font-size="4.5" font-family="monospace" font-weight="bold">1:E.PIANO 1</text>
  <rect x="106" y="11" width="66" height="23" fill="#0d1413" stroke="#192925" />
  <rect x="109" y="14" width="6" height="4" fill="#00a499" /><rect x="117" y="14" width="6" height="4" fill="#00a499" /><rect x="125" y="14" width="6" height="4" fill="#00a499" /><rect x="133" y="14" width="6" height="4" fill="#00a499" />
  <rect x="142" y="14" width="6" height="4" fill="#a855f7" /><rect x="150" y="14" width="6" height="4" fill="#a855f7" /><rect x="158" y="14" width="6" height="4" fill="#a855f7" /><rect x="165" y="14" width="5" height="4" fill="#00a499" />
  <rect x="109" y="21" width="6" height="4" fill="#00a499" /><rect x="117" y="21" width="6" height="4" fill="#00a499" /><rect x="125" y="21" width="6" height="4" fill="#00a499" /><rect x="133" y="21" width="6" height="4" fill="#00a499" />
  <rect x="142" y="21" width="6" height="4" fill="#a855f7" /><rect x="150" y="21" width="6" height="4" fill="#a855f7" /><rect x="158" y="21" width="6" height="4" fill="#a855f7" /><rect x="165" y="21" width="5" height="4" fill="#00a499" />
  <rect x="6" y="37" width="3" height="16" fill="#dc2626" /><rect x="11" y="37" width="3" height="16" fill="#00a499" />
  <rect x="17" y="37" width="4" height="18" fill="#334155" stroke="#000" /><line x1="19" y1="37" x2="19" y2="55" stroke="#fff" stroke-width="1" />
  <rect x="23" y="37" width="4" height="18" fill="#334155" stroke="#000" /><line x1="25" y1="37" x2="25" y2="55" stroke="#fff" stroke-width="1" />
  <rect x="29" y="36" width="147" height="26" fill="#ffffff" stroke="#000" stroke-width="0.5" />
  <line x1="37" y1="36" x2="37" y2="62" stroke="#cbd5e1" /><line x1="45" y1="36" x2="45" y2="62" stroke="#cbd5e1" />
  <line x1="53" y1="36" x2="53" y2="62" stroke="#cbd5e1" /><line x1="61" y1="36" x2="61" y2="62" stroke="#cbd5e1" />
  <line x1="69" y1="36" x2="69" y2="62" stroke="#cbd5e1" /><line x1="77" y1="36" x2="77" y2="62" stroke="#cbd5e1" />
  <line x1="85" y1="36" x2="85" y2="62" stroke="#cbd5e1" /><line x1="93" y1="36" x2="93" y2="62" stroke="#cbd5e1" />
  <line x1="101" y1="36" x2="101" y2="62" stroke="#cbd5e1" /><line x1="109" y1="36" x2="109" y2="62" stroke="#cbd5e1" />
  <line x1="117" y1="36" x2="117" y2="62" stroke="#cbd5e1" /><line x1="125" y1="36" x2="125" y2="62" stroke="#cbd5e1" />
  <line x1="133" y1="36" x2="133" y2="62" stroke="#cbd5e1" /><line x1="141" y1="36" x2="141" y2="62" stroke="#cbd5e1" />
  <line x1="149" y1="36" x2="149" y2="62" stroke="#cbd5e1" /><line x1="157" y1="36" x2="157" y2="62" stroke="#cbd5e1" />
  <line x1="165" y1="36" x2="165" y2="62" stroke="#cbd5e1" /><line x1="173" y1="36" x2="173" y2="62" stroke="#cbd5e1" />
  <rect x="33" y="36" width="3.5" height="15" fill="#000" /><rect x="41" y="36" width="3.5" height="15" fill="#000" />
  <rect x="57" y="36" width="3.5" height="15" fill="#000" /><rect x="65" y="36" width="3.5" height="15" fill="#000" /><rect x="73" y="36" width="3.5" height="15" fill="#000" />
  <rect x="89" y="36" width="3.5" height="15" fill="#000" /><rect x="97" y="36" width="3.5" height="15" fill="#000" />
  <rect x="113" y="36" width="3.5" height="15" fill="#000" /><rect x="121" y="36" width="3.5" height="15" fill="#000" /><rect x="129" y="36" width="3.5" height="15" fill="#000" />
  <rect x="145" y="36" width="3.5" height="15" fill="#000" /><rect x="153" y="36" width="3.5" height="15" fill="#000" /><rect x="169" y="36" width="3.5" height="15" fill="#000" />"###,
            SynthHardwareGraphic::KorgMs20 => r###"<!-- Korg MS-20 Real Life Metro Illustration -->
  <polygon points="10,72 10,24 24,8 156,8 170,24 170,72" fill="#18181b" stroke="#09090b" stroke-width="2" />
  <rect x="16" y="12" width="74" height="44" fill="#27272a" stroke="#3f3f46" stroke-width="1" />
  <text x="20" y="18" fill="#eab308" font-size="4" font-weight="bold">KORG MS-20</text>
  <circle cx="26" cy="28" r="4.5" fill="#18181b" stroke="#71717a" /><line x1="26" y1="28" x2="29" y2="25" stroke="#fff" stroke-width="1.5" />
  <circle cx="38" cy="28" r="4.5" fill="#18181b" stroke="#71717a" /><line x1="38" y1="28" x2="41" y2="25" stroke="#fff" stroke-width="1.5" />
  <circle cx="50" cy="28" r="4.5" fill="#18181b" stroke="#71717a" /><line x1="50" y1="28" x2="53" y2="25" stroke="#fff" stroke-width="1.5" />
  <circle cx="64" cy="28" r="5.5" fill="#18181b" stroke="#eab308" stroke-width="1.5" /><line x1="64" y1="28" x2="67" y2="24" stroke="#eab308" stroke-width="2" />
  <circle cx="78" cy="28" r="5.5" fill="#18181b" stroke="#eab308" stroke-width="1.5" /><line x1="78" y1="28" x2="81" y2="24" stroke="#eab308" stroke-width="2" />
  <circle cx="26" cy="44" r="3.5" fill="#18181b" stroke="#71717a" /><circle cx="36" cy="44" r="3.5" fill="#18181b" stroke="#71717a" />
  <circle cx="46" cy="44" r="3.5" fill="#18181b" stroke="#71717a" /><circle cx="56" cy="44" r="3.5" fill="#18181b" stroke="#71717a" />
  <circle cx="66" cy="44" r="3.5" fill="#18181b" stroke="#71717a" /><circle cx="76" cy="44" r="3.5" fill="#18181b" stroke="#71717a" />
  <rect x="94" y="12" width="70" height="44" fill="#09090b" stroke="#27272a" stroke-width="1" />
  <text x="98" y="18" fill="#ffffff" font-size="3.5" font-family="monospace">PATCH PANEL</text>
  <circle cx="102" cy="24" r="2.5" fill="#a1a1aa" stroke="#000" /><circle cx="102" cy="24" r="1.2" fill="#000" />
  <circle cx="112" cy="24" r="2.5" fill="#a1a1aa" stroke="#000" /><circle cx="112" cy="24" r="1.2" fill="#000" />
  <circle cx="122" cy="24" r="2.5" fill="#a1a1aa" stroke="#000" /><circle cx="122" cy="24" r="1.2" fill="#000" />
  <circle cx="132" cy="24" r="2.5" fill="#a1a1aa" stroke="#000" /><circle cx="132" cy="24" r="1.2" fill="#000" />
  <circle cx="142" cy="24" r="2.5" fill="#a1a1aa" stroke="#000" /><circle cx="142" cy="24" r="1.2" fill="#000" />
  <circle cx="152" cy="24" r="2.5" fill="#a1a1aa" stroke="#000" /><circle cx="152" cy="24" r="1.2" fill="#000" />
  <circle cx="102" cy="34" r="2.5" fill="#a1a1aa" stroke="#000" /><circle cx="102" cy="34" r="1.2" fill="#000" />
  <circle cx="112" cy="34" r="2.5" fill="#a1a1aa" stroke="#000" /><circle cx="112" cy="34" r="1.2" fill="#000" />
  <circle cx="122" cy="34" r="2.5" fill="#a1a1aa" stroke="#000" /><circle cx="122" cy="34" r="1.2" fill="#000" />
  <circle cx="132" cy="34" r="2.5" fill="#a1a1aa" stroke="#000" /><circle cx="132" cy="34" r="1.2" fill="#000" />
  <circle cx="142" cy="34" r="2.5" fill="#a1a1aa" stroke="#000" /><circle cx="142" cy="34" r="1.2" fill="#000" />
  <circle cx="152" cy="34" r="2.5" fill="#a1a1aa" stroke="#000" /><circle cx="152" cy="34" r="1.2" fill="#000" />
  <circle cx="102" cy="44" r="2.5" fill="#a1a1aa" stroke="#000" /><circle cx="102" cy="44" r="1.2" fill="#000" />
  <circle cx="112" cy="44" r="2.5" fill="#a1a1aa" stroke="#000" /><circle cx="112" cy="44" r="1.2" fill="#000" />
  <circle cx="122" cy="44" r="2.5" fill="#a1a1aa" stroke="#000" /><circle cx="122" cy="44" r="1.2" fill="#000" />
  <circle cx="132" cy="44" r="2.5" fill="#a1a1aa" stroke="#000" /><circle cx="132" cy="44" r="1.2" fill="#000" />
  <circle cx="142" cy="44" r="2.5" fill="#a1a1aa" stroke="#000" /><circle cx="142" cy="44" r="1.2" fill="#000" />
  <circle cx="152" cy="44" r="2.5" fill="#a1a1aa" stroke="#000" /><circle cx="152" cy="44" r="1.2" fill="#000" />
  <line x1="105" y1="24" x2="109" y2="24" stroke="#ffffff" stroke-width="0.8" />
  <line x1="125" y1="24" x2="129" y2="24" stroke="#ffffff" stroke-width="0.8" />
  <line x1="112" y1="27" x2="112" y2="31" stroke="#ffffff" stroke-width="0.8" />
  <rect x="14" y="58" width="6" height="12" fill="#3f3f46" stroke="#000" /><circle cx="24" cy="64" r="2.5" fill="#ef4444" />
  <rect x="30" y="57" width="136" height="15" fill="#ffffff" stroke="#000" stroke-width="0.5" />
  <rect x="35" y="57" width="3" height="9" fill="#000" /><rect x="43" y="57" width="3" height="9" fill="#000" />
  <rect x="57" y="57" width="3" height="9" fill="#000" /><rect x="65" y="57" width="3" height="9" fill="#000" /><rect x="73" y="57" width="3" height="9" fill="#000" />
  <rect x="87" y="57" width="3" height="9" fill="#000" /><rect x="95" y="57" width="3" height="9" fill="#000" />
  <rect x="109" y="57" width="3" height="9" fill="#000" /><rect x="117" y="57" width="3" height="9" fill="#000" /><rect x="125" y="57" width="3" height="9" fill="#000" />
  <rect x="139" y="57" width="3" height="9" fill="#000" /><rect x="147" y="57" width="3" height="9" fill="#000" />"###,
            SynthHardwareGraphic::SequentialProphet5 => r###"<!-- Sequential Circuits Prophet-5 Real Life Metro Illustration -->
  <rect x="4" y="8" width="12" height="56" fill="#78350f" stroke="#451a03" stroke-width="1.5" />
  <rect x="164" y="8" width="12" height="56" fill="#78350f" stroke="#451a03" stroke-width="1.5" />
  <rect x="4" y="58" width="172" height="6" fill="#78350f" stroke="#451a03" stroke-width="1" />
  <rect x="16" y="8" width="148" height="50" fill="#111827" stroke="#030712" stroke-width="1" />
  <text x="20" y="16" fill="#ffffff" font-size="4.5" font-family="sans-serif" font-weight="bold">Sequential Circuits</text>
  <text x="68" y="16" fill="#ffffff" font-size="4.5" font-family="sans-serif" font-weight="bold">Prophet-5</text>
  <rect x="20" y="34" width="4" height="18" fill="#92400e" stroke="#451a03" />
  <rect x="27" y="34" width="4" height="18" fill="#92400e" stroke="#451a03" />
  <rect x="84" y="12" width="14" height="8" fill="#000000" stroke="#374151" />
  <text x="86.5" y="18" fill="#ef4444" font-size="6" font-family="monospace" font-weight="bold">41</text>
  <circle cx="38" cy="24" r="3.5" fill="#1f2937" stroke="#9ca3af" /><circle cx="38" cy="24" r="1.5" fill="#e5e7eb" /><line x1="38" y1="24" x2="40" y2="22" stroke="#fff" />
  <circle cx="48" cy="24" r="3.5" fill="#1f2937" stroke="#9ca3af" /><circle cx="48" cy="24" r="1.5" fill="#e5e7eb" /><line x1="48" y1="24" x2="50" y2="22" stroke="#fff" />
  <circle cx="58" cy="24" r="3.5" fill="#1f2937" stroke="#9ca3af" /><circle cx="58" cy="24" r="1.5" fill="#e5e7eb" /><line x1="58" y1="24" x2="60" y2="22" stroke="#fff" />
  <circle cx="68" cy="24" r="3.5" fill="#1f2937" stroke="#9ca3af" /><circle cx="68" cy="24" r="1.5" fill="#e5e7eb" /><line x1="68" y1="24" x2="70" y2="22" stroke="#fff" />
  <circle cx="106" cy="24" r="3.5" fill="#1f2937" stroke="#9ca3af" /><circle cx="106" cy="24" r="1.5" fill="#e5e7eb" /><line x1="106" y1="24" x2="108" y2="22" stroke="#fff" />
  <circle cx="116" cy="24" r="3.5" fill="#1f2937" stroke="#9ca3af" /><circle cx="116" cy="24" r="1.5" fill="#e5e7eb" /><line x1="116" y1="24" x2="118" y2="22" stroke="#fff" />
  <circle cx="126" cy="24" r="3.5" fill="#1f2937" stroke="#9ca3af" /><circle cx="126" cy="24" r="1.5" fill="#e5e7eb" /><line x1="126" y1="24" x2="128" y2="22" stroke="#fff" />
  <circle cx="136" cy="24" r="3.5" fill="#1f2937" stroke="#9ca3af" /><circle cx="136" cy="24" r="1.5" fill="#e5e7eb" /><line x1="136" y1="24" x2="138" y2="22" stroke="#fff" />
  <circle cx="146" cy="24" r="3.5" fill="#1f2937" stroke="#9ca3af" /><circle cx="146" cy="24" r="1.5" fill="#e5e7eb" /><line x1="146" y1="24" x2="148" y2="22" stroke="#fff" />
  <circle cx="156" cy="24" r="3.5" fill="#1f2937" stroke="#9ca3af" /><circle cx="156" cy="24" r="1.5" fill="#e5e7eb" /><line x1="156" y1="24" x2="158" y2="22" stroke="#fff" />
  <rect x="34" y="36" width="130" height="22" fill="#ffffff" stroke="#000" stroke-width="0.5" />
  <rect x="38" y="36" width="3" height="13" fill="#000" /><rect x="46" y="36" width="3" height="13" fill="#000" />
  <rect x="60" y="36" width="3" height="13" fill="#000" /><rect x="68" y="36" width="3" height="13" fill="#000" /><rect x="76" y="36" width="3" height="13" fill="#000" />
  <rect x="90" y="36" width="3" height="13" fill="#000" /><rect x="98" y="36" width="3" height="13" fill="#000" />
  <rect x="112" y="36" width="3" height="13" fill="#000" /><rect x="120" y="36" width="3" height="13" fill="#000" /><rect x="128" y="36" width="3" height="13" fill="#000" />
  <rect x="142" y="36" width="3" height="13" fill="#000" /><rect x="150" y="36" width="3" height="13" fill="#000" />"###,
            SynthHardwareGraphic::MoogSubsequent37 => r###"<!-- Moog Subsequent 37 Real Life Metro Illustration -->
  <polygon points="6,68 6,24 14,8 22,8 22,68" fill="#854d0e" stroke="#451a03" stroke-width="1.5" />
  <polygon points="158,68 158,8 166,8 174,24 174,68" fill="#854d0e" stroke="#451a03" stroke-width="1.5" />
  <rect x="22" y="8" width="136" height="40" fill="#18181b" stroke="#09090b" stroke-width="1" />
  <circle cx="90" cy="26" r="12" fill="#09090b" stroke="#3f3f46" stroke-width="1.5" />
  <circle cx="90" cy="26" r="8" fill="#27272a" />
  <line x1="90" y1="26" x2="94" y2="16" stroke="#ffffff" stroke-width="2.5" />
  <text x="82" y="38" fill="#f59e0b" font-size="3" font-family="sans-serif" font-weight="bold">CUTOFF</text>
  <circle cx="36" cy="20" r="3.5" fill="#27272a" stroke="#71717a" /><circle cx="46" cy="20" r="3.5" fill="#27272a" stroke="#71717a" />
  <circle cx="56" cy="20" r="3.5" fill="#27272a" stroke="#71717a" /><circle cx="66" cy="20" r="3.5" fill="#27272a" stroke="#71717a" />
  <circle cx="114" cy="20" r="3.5" fill="#27272a" stroke="#71717a" /><circle cx="124" cy="20" r="3.5" fill="#27272a" stroke="#71717a" />
  <circle cx="134" cy="20" r="3.5" fill="#27272a" stroke="#71717a" /><circle cx="144" cy="20" r="3.5" fill="#27272a" stroke="#71717a" />
  <rect x="25" y="46" width="4" height="16" fill="#0284c7" stroke="#0369a1" />
  <rect x="31" y="46" width="4" height="16" fill="#0284c7" stroke="#0369a1" />
  <rect x="38" y="46" width="120" height="22" fill="#ffffff" stroke="#000" stroke-width="0.5" />
  <rect x="42" y="46" width="3" height="13" fill="#000" /><rect x="50" y="46" width="3" height="13" fill="#000" />
  <rect x="64" y="46" width="3" height="13" fill="#000" /><rect x="72" y="46" width="3" height="13" fill="#000" /><rect x="80" y="46" width="3" height="13" fill="#000" />
  <rect x="94" y="46" width="3" height="13" fill="#000" /><rect x="102" y="46" width="3" height="13" fill="#000" />
  <rect x="116" y="46" width="3" height="13" fill="#000" /><rect x="124" y="46" width="3" height="13" fill="#000" /><rect x="132" y="46" width="3" height="13" fill="#000" />
  <rect x="146" y="46" width="3" height="13" fill="#000" />"###,
            SynthHardwareGraphic::ClaviaNordLead => r###"<!-- Clavia Nord Lead 2X Real Life Metro Illustration -->
  <rect x="6" y="8" width="168" height="54" fill="#dc2626" stroke="#991b1b" stroke-width="2" />
  <rect x="10" y="28" width="16" height="28" fill="#7f1d1d" />
  <polygon points="14,46 17,34 20,46" fill="#92400e" stroke="#451a03" />
  <rect x="21" y="34" width="3.5" height="18" fill="#9ca3af" stroke="#4b5563" />
  <rect x="30" y="11" width="138" height="23" fill="#991b1b" />
  <rect x="34" y="14" width="12" height="7" fill="#000000" />
  <text x="35.5" y="19" fill="#ef4444" font-size="4.5" font-family="monospace">001</text>
  <circle cx="54" cy="17" r="3" fill="#18181b" /><circle cx="64" cy="17" r="3" fill="#18181b" /><circle cx="74" cy="17" r="3" fill="#18181b" />
  <circle cx="84" cy="17" r="3" fill="#18181b" /><circle cx="94" cy="17" r="3" fill="#18181b" /><circle cx="104" cy="17" r="3" fill="#18181b" />
  <circle cx="114" cy="17" r="3" fill="#18181b" /><circle cx="124" cy="17" r="3" fill="#18181b" /><circle cx="134" cy="17" r="3" fill="#18181b" />
  <circle cx="144" cy="17" r="3" fill="#18181b" /><circle cx="154" cy="17" r="3" fill="#18181b" />
  <circle cx="54" cy="26" r="3" fill="#18181b" /><circle cx="64" cy="26" r="3" fill="#18181b" /><circle cx="74" cy="26" r="3" fill="#18181b" />
  <circle cx="84" cy="26" r="3" fill="#18181b" /><circle cx="94" cy="26" r="3" fill="#18181b" /><circle cx="104" cy="26" r="3" fill="#18181b" />
  <circle cx="114" cy="26" r="3" fill="#18181b" /><circle cx="124" cy="26" r="3" fill="#18181b" /><circle cx="134" cy="26" r="3" fill="#18181b" />
  <circle cx="144" cy="26" r="3" fill="#18181b" /><circle cx="154" cy="26" r="3" fill="#18181b" />
  <rect x="30" y="36" width="140" height="24" fill="#ffffff" stroke="#000" stroke-width="0.5" />
  <rect x="35" y="36" width="3" height="14" fill="#000" /><rect x="43" y="36" width="3" height="14" fill="#000" />
  <rect x="57" y="36" width="3" height="14" fill="#000" /><rect x="65" y="36" width="3" height="14" fill="#000" /><rect x="73" y="36" width="3" height="14" fill="#000" />
  <rect x="87" y="36" width="3" height="14" fill="#000" /><rect x="95" y="36" width="3" height="14" fill="#000" />
  <rect x="109" y="36" width="3" height="14" fill="#000" /><rect x="117" y="36" width="3" height="14" fill="#000" /><rect x="125" y="36" width="3" height="14" fill="#000" />
  <rect x="139" y="36" width="3" height="14" fill="#000" /><rect x="147" y="36" width="3" height="14" fill="#000" /><rect x="161" y="36" width="3" height="14" fill="#000" />"###,
            SynthHardwareGraphic::CasioRz1 => r###"<!-- Casio RZ-1 Real Life Metro Illustration -->
  <rect x="8" y="6" width="164" height="68" fill="#334155" stroke="#1e293b" stroke-width="2" />
  <text x="14" y="16" fill="#ffffff" font-size="5" font-weight="bold">CASIO RZ-1</text>
  <text x="54" y="16" fill="#38bdf8" font-size="4">SAMPLING RHYTHM COMPOSER</text>
  <rect x="14" y="20" width="32" height="12" fill="#0f172a" stroke="#1e293b" />
  <text x="16" y="27" fill="#38bdf8" font-size="4" font-family="monospace">SAMPLE 0.8s</text>
  <rect x="56" y="18" width="2" height="16" fill="#000" /><rect x="55" y="22" width="4" height="4" fill="#38bdf8" />
  <rect x="64" y="18" width="2" height="16" fill="#000" /><rect x="63" y="25" width="4" height="4" fill="#38bdf8" />
  <rect x="72" y="18" width="2" height="16" fill="#000" /><rect x="71" y="20" width="4" height="4" fill="#38bdf8" />
  <rect x="80" y="18" width="2" height="16" fill="#000" /><rect x="79" y="27" width="4" height="4" fill="#38bdf8" />
  <rect x="14" y="40" width="22" height="14" fill="#1e293b" stroke="#64748b" /><text x="18" y="48" fill="#fff" font-size="3">TOM 1</text>
  <rect x="40" y="40" width="22" height="14" fill="#1e293b" stroke="#64748b" /><text x="44" y="48" fill="#fff" font-size="3">TOM 2</text>
  <rect x="66" y="40" width="22" height="14" fill="#1e293b" stroke="#64748b" /><text x="70" y="48" fill="#fff" font-size="3">TOM 3</text>
  <rect x="92" y="40" width="22" height="14" fill="#1e293b" stroke="#64748b" /><text x="96" y="48" fill="#fff" font-size="3">RIM</text>
  <rect x="118" y="40" width="22" height="14" fill="#0284c7" stroke="#0369a1" /><text x="122" y="48" fill="#fff" font-size="3">SAMP 1</text>
  <rect x="144" y="40" width="22" height="14" fill="#0284c7" stroke="#0369a1" /><text x="148" y="48" fill="#fff" font-size="3">SAMP 2</text>
  <rect x="14" y="57" width="22" height="14" fill="#1e293b" stroke="#64748b" /><text x="18" y="65" fill="#fff" font-size="3">BASS</text>
  <rect x="40" y="57" width="22" height="14" fill="#1e293b" stroke="#64748b" /><text x="44" y="65" fill="#fff" font-size="3">SNARE</text>
  <rect x="66" y="57" width="22" height="14" fill="#1e293b" stroke="#64748b" /><text x="70" y="65" fill="#fff" font-size="3">CLAP</text>
  <rect x="92" y="57" width="22" height="14" fill="#1e293b" stroke="#64748b" /><text x="96" y="65" fill="#fff" font-size="3">HAT</text>
  <rect x="118" y="57" width="22" height="14" fill="#0284c7" stroke="#0369a1" /><text x="122" y="65" fill="#fff" font-size="3">SAMP 3</text>
  <rect x="144" y="57" width="22" height="14" fill="#0284c7" stroke="#0369a1" /><text x="148" y="65" fill="#fff" font-size="3">SAMP 4</text>"###,
            SynthHardwareGraphic::EnsoniqFizmo => r###"<!-- Ensoniq Fizmo Real Life Metro Illustration -->
  <rect x="4" y="8" width="172" height="54" fill="#4c1d95" stroke="#2e1065" stroke-width="2" />
  <text x="10" y="16" fill="#f97316" font-size="5" font-weight="bold">ENSONIQ FIZMO</text>
  <text x="68" y="16" fill="#22c55e" font-size="4">REALTIME TRANSWAVE</text>
  <circle cx="24" cy="28" r="6" fill="#f97316" stroke="#c2410c" /><circle cx="24" cy="28" r="9" fill="none" stroke="#22c55e" stroke-dasharray="2,2" />
  <circle cx="44" cy="28" r="6" fill="#22c55e" stroke="#15803d" /><circle cx="44" cy="28" r="9" fill="none" stroke="#f97316" stroke-dasharray="2,2" />
  <circle cx="64" cy="28" r="6" fill="#f97316" stroke="#c2410c" /><circle cx="64" cy="28" r="9" fill="none" stroke="#22c55e" stroke-dasharray="2,2" />
  <circle cx="84" cy="28" r="6" fill="#22c55e" stroke="#15803d" /><circle cx="84" cy="28" r="9" fill="none" stroke="#f97316" stroke-dasharray="2,2" />
  <circle cx="104" cy="28" r="6" fill="#f97316" stroke="#c2410c" /><circle cx="104" cy="28" r="9" fill="none" stroke="#22c55e" stroke-dasharray="2,2" />
  <polygon points="136,18 144,28 136,38 128,28" fill="none" stroke="#c084fc" stroke-width="1.5" />
  <circle cx="136" cy="28" r="3" fill="#22c55e" />
  <rect x="18" y="42" width="154" height="18" fill="#ffffff" stroke="#000" stroke-width="0.5" />
  <rect x="23" y="42" width="3" height="10" fill="#000" /><rect x="31" y="42" width="3" height="10" fill="#000" />
  <rect x="45" y="42" width="3" height="10" fill="#000" /><rect x="53" y="42" width="3" height="10" fill="#000" /><rect x="61" y="42" width="3" height="10" fill="#000" />
  <rect x="75" y="42" width="3" height="10" fill="#000" /><rect x="83" y="42" width="3" height="10" fill="#000" />
  <rect x="97" y="42" width="3" height="10" fill="#000" /><rect x="105" y="42" width="3" height="10" fill="#000" /><rect x="113" y="42" width="3" height="10" fill="#000" />
  <rect x="127" y="42" width="3" height="10" fill="#000" /><rect x="135" y="42" width="3" height="10" fill="#000" />
  <rect x="149" y="42" width="3" height="10" fill="#000" /><rect x="157" y="42" width="3" height="10" fill="#000" /><rect x="165" y="42" width="3" height="10" fill="#000" />"###,
            SynthHardwareGraphic::EmuOrbit3 => r###"<!-- E-MU Orbit-3 / XL-1 Real Life Metro Illustration (1U Rack Unit) -->
  <rect x="2" y="16" width="176" height="38" fill="#ffe600" stroke="#ca8a04" stroke-width="1.5" />
  <line x1="10" y1="16" x2="10" y2="54" stroke="#000" stroke-width="1.5" />
  <circle cx="6" cy="23" r="2.5" fill="#1e293b" /><circle cx="6" cy="47" r="2.5" fill="#1e293b" />
  <line x1="170" y1="16" x2="170" y2="54" stroke="#000" stroke-width="1.5" />
  <circle cx="174" cy="23" r="2.5" fill="#1e293b" /><circle cx="174" cy="47" r="2.5" fill="#1e293b" />
  <circle cx="22" cy="35" r="5" fill="#0f172a" stroke="#334155" /><line x1="22" y1="35" x2="24" y2="31" stroke="#ffe600" stroke-width="1.5" />
  <circle cx="35" cy="35" r="5" fill="#0f172a" stroke="#334155" /><line x1="35" y1="35" x2="37" y2="31" stroke="#ffe600" stroke-width="1.5" />
  <circle cx="48" cy="35" r="5" fill="#0f172a" stroke="#334155" /><line x1="48" y1="35" x2="50" y2="31" stroke="#ffe600" stroke-width="1.5" />
  <circle cx="61" cy="35" r="5" fill="#0f172a" stroke="#334155" /><line x1="61" y1="35" x2="63" y2="31" stroke="#ffe600" stroke-width="1.5" />
  <rect x="74" y="22" width="52" height="26" fill="#14532d" stroke="#052e16" stroke-width="2" />
  <text x="78" y="32" fill="#86efac" font-size="4.5" font-family="monospace" font-weight="bold">ORBIT-3</text>
  <text x="78" y="41" fill="#86efac" font-size="3.5" font-family="monospace">P001 AcidBass</text>
  <circle cx="142" cy="35" r="8" fill="#0f172a" stroke="#475569" stroke-width="1.5" />
  <rect x="156" y="26" width="6" height="6" fill="#0f172a" stroke="#475569" /><rect x="156" y="38" width="6" height="6" fill="#0f172a" stroke="#475569" />"###,
            SynthHardwareGraphic::WaldorfBlofeld => r###"<!-- Waldorf Blofeld Real Life Metro Illustration -->
  <rect x="10" y="10" width="160" height="52" fill="#f8fafc" stroke="#cbd5e1" stroke-width="2" />
  <rect x="16" y="15" width="6" height="6" fill="#dc2626" />
  <text x="26" y="20" fill="#0f172a" font-size="5" font-weight="bold">waldorf</text>
  <text x="54" y="20" fill="#64748b" font-size="4">blofeld</text>
  <rect x="16" y="26" width="50" height="28" fill="#0284c7" stroke="#0369a1" stroke-width="1" />
  <text x="20" y="36" fill="#ffffff" font-size="4.5" font-family="monospace">WT: Alt 1</text>
  <polygon points="22,46 32,40 42,48 54,41" fill="none" stroke="#ffffff" stroke-width="1.5" />
  <circle cx="84" cy="22" r="5.5" fill="#e2e8f0" stroke="#94a3b8" stroke-width="1.5" /><line x1="84" y1="22" x2="86" y2="18" stroke="#000" />
  <circle cx="104" cy="22" r="5.5" fill="#e2e8f0" stroke="#94a3b8" stroke-width="1.5" /><line x1="104" y1="22" x2="106" y2="18" stroke="#000" />
  <circle cx="124" cy="22" r="5.5" fill="#e2e8f0" stroke="#94a3b8" stroke-width="1.5" /><line x1="124" y1="22" x2="126" y2="18" stroke="#000" />
  <circle cx="144" cy="22" r="5.5" fill="#e2e8f0" stroke="#94a3b8" stroke-width="1.5" /><line x1="144" y1="22" x2="146" y2="18" stroke="#000" />
  <circle cx="94" cy="44" r="5.5" fill="#e2e8f0" stroke="#94a3b8" stroke-width="1.5" /><line x1="94" y1="44" x2="96" y2="40" stroke="#000" />
  <circle cx="114" cy="44" r="5.5" fill="#e2e8f0" stroke="#94a3b8" stroke-width="1.5" /><line x1="114" y1="44" x2="116" y2="40" stroke="#000" />
  <circle cx="134" cy="44" r="5.5" fill="#e2e8f0" stroke="#94a3b8" stroke-width="1.5" /><line x1="134" y1="44" x2="136" y2="40" stroke="#000" />"###,
            SynthHardwareGraphic::GenericKeyboard => r###"<!-- Generic Keyboard Real Life Metro Illustration -->
  <rect x="6" y="10" width="168" height="52" fill="#1e293b" stroke="#0f172a" stroke-width="1.5" />
  <circle cx="26" cy="24" r="4" fill="#3b82f6" /><circle cx="42" cy="24" r="4" fill="#3b82f6" />
  <circle cx="58" cy="24" r="4" fill="#3b82f6" /><circle cx="74" cy="24" r="4" fill="#3b82f6" />
  <rect x="90" y="16" width="30" height="14" fill="#0f172a" /><text x="94" y="25" fill="#38bdf8" font-size="4" font-family="monospace">PATCH 01</text>
  <rect x="130" y="18" width="8" height="6" fill="#64748b" /><rect x="142" y="18" width="8" height="6" fill="#64748b" /><rect x="154" y="18" width="8" height="6" fill="#64748b" />
  <rect x="22" y="38" width="148" height="22" fill="#ffffff" stroke="#000" stroke-width="0.5" />
  <rect x="28" y="38" width="3.5" height="13" fill="#000" /><rect x="36" y="38" width="3.5" height="13" fill="#000" />
  <rect x="52" y="38" width="3.5" height="13" fill="#000" /><rect x="60" y="38" width="3.5" height="13" fill="#000" /><rect x="68" y="38" width="3.5" height="13" fill="#000" />
  <rect x="84" y="38" width="3.5" height="13" fill="#000" /><rect x="92" y="38" width="3.5" height="13" fill="#000" />
  <rect x="108" y="38" width="3.5" height="13" fill="#000" /><rect x="116" y="38" width="3.5" height="13" fill="#000" /><rect x="124" y="38" width="3.5" height="13" fill="#000" />
  <rect x="140" y="38" width="3.5" height="13" fill="#000" /><rect x="148" y="38" width="3.5" height="13" fill="#000" />"###,
        };

        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 180 72" width="{width}" height="{height}" style="display: block; shape-rendering: geometricPrecision;">{inner}</svg>"#,
            width = width,
            height = height,
            inner = inner
        )
    }

    /// Automatically maps any synthesizer model and manufacturer to its authentic real-life hardware graphic
    pub fn for_model(manufacturer: &str, model: &str) -> Self {
        let mfg = manufacturer.to_lowercase();
        let mdl = model.to_lowercase();

        if mdl.contains("303") || mdl.contains("bass line") {
            return SynthHardwareGraphic::RolandTb303;
        }
        if mdl.contains("808") || mdl.contains("909") || mdl.contains("606") || mdl.contains("707") {
            return SynthHardwareGraphic::RolandTr808;
        }
        if mdl.contains("juno") || mdl.contains("jupiter") || mdl.contains("jx-3p") || mdl.contains("jx-8p") {
            return SynthHardwareGraphic::RolandJuno106;
        }
        if mdl.contains("dx7") || mdl.contains("tx802") || mdl.contains("tx81z") || mdl.contains("dx1") || mdl.contains("dx5") || mdl.contains("fm") {
            return SynthHardwareGraphic::YamahaDx7;
        }
        if mdl.contains("ms-20") || mdl.contains("ms20") || mdl.contains("ms-10") || mdl.contains("modular") || mdl.contains("2600") {
            return SynthHardwareGraphic::KorgMs20;
        }
        if mdl.contains("prophet") || mdl.contains("pro-one") || mdl.contains("sequential") {
            return SynthHardwareGraphic::SequentialProphet5;
        }
        if mdl.contains("moog") || mdl.contains("subsequent") || mdl.contains("sub 37") || mdl.contains("minimoog") || mdl.contains("voyager") {
            return SynthHardwareGraphic::MoogSubsequent37;
        }
        if mdl.contains("nord") || mdl.contains("clavia") || mdl.contains("lead") {
            return SynthHardwareGraphic::ClaviaNordLead;
        }
        if mdl.contains("rz-1") || mdl.contains("rz1") || mdl.contains("cz-101") || mdl.contains("cz101") || mdl.contains("cz-1") || mdl.contains("sampling") {
            return SynthHardwareGraphic::CasioRz1;
        }
        if mdl.contains("fizmo") || mdl.contains("transwave") || mdl.contains("vfx") || mdl.contains("asr") {
            return SynthHardwareGraphic::EnsoniqFizmo;
        }
        if mdl.contains("orbit") || mdl.contains("proteus") || mdl.contains("planet phatt") || mdl.contains("audity") || mdl.contains("jv-1080") || mdl.contains("rack") {
            return SynthHardwareGraphic::EmuOrbit3;
        }
        if mdl.contains("blofeld") || mdl.contains("waldorf") || mdl.contains("pulse") || mdl.contains("q") {
            return SynthHardwareGraphic::WaldorfBlofeld;
        }

        // Fallbacks based on brand or type
        if mfg.contains("roland") {
            SynthHardwareGraphic::RolandJuno106
        } else if mfg.contains("yamaha") {
            SynthHardwareGraphic::YamahaDx7
        } else if mfg.contains("korg") {
            SynthHardwareGraphic::KorgMs20
        } else if mfg.contains("moog") {
            SynthHardwareGraphic::MoogSubsequent37
        } else if mfg.contains("sequential") || mfg.contains("dave smith") {
            SynthHardwareGraphic::SequentialProphet5
        } else {
            SynthHardwareGraphic::GenericKeyboard
        }
    }
}


