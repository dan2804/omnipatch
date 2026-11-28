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
