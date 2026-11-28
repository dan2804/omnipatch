use serde::{Deserialize, Serialize};

/// Vibrancy modes for Windows 8 Metro UI styling
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VibrancyMode {
    /// Full solid color blocks across entire module panels (authentic saturated Metro)
    SolidColor,
    /// Pure white canvas with vivid neon accent headers and controls (Surface RT style)
    SurfaceLight,
    /// Deep dark studio background with fluorescent glowing tracks and accents
    NeonDark,
}

impl Default for VibrancyMode {
    fn default() -> Self {
        Self::SolidColor
    }
}

/// A comprehensive color palette for Metro UI layouts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetroPalette {
    pub page_bg: String,
    pub card_bg: String,
    pub text_primary: String,
    pub text_secondary: String,
    pub accent_primary: String,
    /// Column 1 background / accent color
    pub col1: String,
    pub col1_text: String,
    /// Column 2 background / accent color
    pub col2: String,
    pub col2_text: String,
    /// Column 3 background / accent color
    pub col3: String,
    pub col3_text: String,
    /// Column 4 background / accent color
    pub col4: String,
    pub col4_text: String,
    /// Column 5 background / accent color
    pub col5: String,
    pub col5_text: String,
    /// Rainbow / multi-stripe accent colors
    pub stripes: Vec<String>,
}

/// Complete theme definition for a Metro UI view
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetroTheme {
    pub id: String,
    pub name: String,
    pub manufacturer_badge: String,
    pub mode: VibrancyMode,
    pub palette: MetroPalette,
}

impl MetroTheme {
    /// Roland Juno-106 authentic 5-stripe rainbow theme
    pub fn juno_106() -> Self {
        Self {
            id: "juno_106".to_string(),
            name: "Juno-106 Rainbow".to_string(),
            manufacturer_badge: "ROLAND".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#1c1527".to_string(),
                card_bg: "rgba(0, 0, 0, 0.2)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#d4d4d8".to_string(),
                accent_primary: "#ff5500".to_string(),
                col1: "#ff5500".to_string(), // DCO Warm Orange
                col1_text: "#ffffff".to_string(),
                col2: "#0078d7".to_string(), // VCF Roland Blue
                col2_text: "#ffffff".to_string(),
                col3: "#f59e0b".to_string(), // ADSR Warm Amber
                col3_text: "#000000".to_string(),
                col4: "#008a00".to_string(), // Chorus Emerald
                col4_text: "#ffffff".to_string(),
                col5: "#8a2be2".to_string(), // LFO Violet
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#e51400".to_string(),
                    "#ff5500".to_string(),
                    "#f59e0b".to_string(),
                    "#008a00".to_string(),
                    "#0078d7".to_string(),
                ],
            },
        }
    }

    /// Roland TR-808 Rhythm Composer (Signature 16-Step Button Colors)
    pub fn roland_tr_808() -> Self {
        Self {
            id: "roland_tr_808".to_string(),
            name: "TR-808 Rhythm Matrix".to_string(),
            manufacturer_badge: "ROLAND".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#181412".to_string(),
                card_bg: "rgba(0, 0, 0, 0.3)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#fdba74".to_string(),
                accent_primary: "#ea580c".to_string(),
                col1: "#dc2626".to_string(), // 808 Step Red
                col1_text: "#ffffff".to_string(),
                col2: "#ea580c".to_string(), // 808 Step Orange
                col2_text: "#ffffff".to_string(),
                col3: "#eab308".to_string(), // 808 Step Yellow
                col3_text: "#000000".to_string(),
                col4: "#f5f5f4".to_string(), // 808 Step Cream White
                col4_text: "#000000".to_string(),
                col5: "#78716c".to_string(), // 808 Charcoal Chassis
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#dc2626".to_string(),
                    "#ea580c".to_string(),
                    "#eab308".to_string(),
                    "#f5f5f4".to_string(),
                ],
            },
        }
    }

    /// Yamaha DX7-II FM Jade Teal theme
    pub fn yamaha_dx7() -> Self {
        Self {
            id: "yamaha_dx7".to_string(),
            name: "DX7 FM Jade Teal".to_string(),
            manufacturer_badge: "YAMAHA".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#0c1716".to_string(),
                card_bg: "rgba(0, 0, 0, 0.25)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#a7f3d0".to_string(),
                accent_primary: "#00a499".to_string(),
                col1: "#00a499".to_string(), // Jade Teal
                col1_text: "#000000".to_string(),
                col2: "#059669".to_string(), // Operator Emerald
                col2_text: "#ffffff".to_string(),
                col3: "#d97706".to_string(), // Amber Envelope
                col3_text: "#ffffff".to_string(),
                col4: "#0284c7".to_string(), // Alg Sky Blue
                col4_text: "#ffffff".to_string(),
                col5: "#7c3aed".to_string(), // Digital Violet
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#00a499".to_string(),
                    "#059669".to_string(),
                    "#10b981".to_string(),
                    "#d97706".to_string(),
                    "#0284c7".to_string(),
                ],
            },
        }
    }

    /// Clavia Nord Lead Fire Red theme
    pub fn nord_lead() -> Self {
        Self {
            id: "nord_lead".to_string(),
            name: "Nord Fire Red".to_string(),
            manufacturer_badge: "CLAVIA".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#1c0d10".to_string(),
                card_bg: "rgba(0, 0, 0, 0.25)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#fecdd3".to_string(),
                accent_primary: "#d90429".to_string(),
                col1: "#d90429".to_string(), // Nord Crimson
                col1_text: "#ffffff".to_string(),
                col2: "#ff4d6d".to_string(), // Salmon Coral
                col2_text: "#000000".to_string(),
                col3: "#f59e0b".to_string(), // Sunlight Gold
                col3_text: "#000000".to_string(),
                col4: "#b5179e".to_string(), // Deep Magenta
                col4_text: "#ffffff".to_string(),
                col5: "#ef233c".to_string(), // Bright Scarlet
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#d90429".to_string(),
                    "#ef233c".to_string(),
                    "#f59e0b".to_string(),
                    "#d90429".to_string(),
                    "#111116".to_string(),
                ],
            },
        }
    }

    /// E-MU Orbit-3 / Planet Phatt Acid Neon theme
    pub fn emu_orbit() -> Self {
        Self {
            id: "emu_orbit".to_string(),
            name: "E-MU Acid Neon".to_string(),
            manufacturer_badge: "E-MU".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#161608".to_string(),
                card_bg: "rgba(0, 0, 0, 0.3)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#fef08a".to_string(),
                accent_primary: "#ffe600".to_string(),
                col1: "#ffe600".to_string(), // Acid Yellow
                col1_text: "#000000".to_string(),
                col2: "#10b981".to_string(), // Acid Emerald
                col2_text: "#000000".to_string(),
                col3: "#a855f7".to_string(), // Rave Purple
                col3_text: "#ffffff".to_string(),
                col4: "#06b6d4".to_string(), // Radioactive Cyan
                col4_text: "#000000".to_string(),
                col5: "#ec4899".to_string(), // Club Hot Pink
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#ffe600".to_string(),
                    "#10b981".to_string(),
                    "#a855f7".to_string(),
                    "#06b6d4".to_string(),
                    "#ec4899".to_string(),
                ],
            },
        }
    }

    /// Casio CZ / RZ Tri-Color theme
    pub fn casio_cz() -> Self {
        Self {
            id: "casio_cz".to_string(),
            name: "Casio Tri-Color".to_string(),
            manufacturer_badge: "CASIO".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#0c131a".to_string(),
                card_bg: "rgba(0, 0, 0, 0.25)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#bae6fd".to_string(),
                accent_primary: "#0284c7".to_string(),
                col1: "#0284c7".to_string(), // Casio Blue
                col1_text: "#ffffff".to_string(),
                col2: "#ef4444".to_string(), // Casio Red
                col2_text: "#ffffff".to_string(),
                col3: "#eab308".to_string(), // Casio Yellow
                col3_text: "#000000".to_string(),
                col4: "#10b981".to_string(), // Casio Green
                col4_text: "#ffffff".to_string(),
                col5: "#6366f1".to_string(), // Casio Indigo
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#0284c7".to_string(),
                    "#ef4444".to_string(),
                    "#eab308".to_string(),
                    "#10b981".to_string(),
                    "#6366f1".to_string(),
                ],
            },
        }
    }

    /// Moog Vintage (Warm Walnut, Tangerine Amber, Classic Cream)
    pub fn moog_vintage() -> Self {
        Self {
            id: "moog_vintage".to_string(),
            name: "Moog Vintage Walnut".to_string(),
            manufacturer_badge: "MOOG".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#1c140e".to_string(), // Dark Walnut Wood
                card_bg: "rgba(0, 0, 0, 0.28)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#fed7aa".to_string(),
                accent_primary: "#f97316".to_string(),
                col1: "#f97316".to_string(), // Amber Wheel Tangerine
                col1_text: "#000000".to_string(),
                col2: "#1d4ed8".to_string(), // Moog Royal Blue Rocker
                col2_text: "#ffffff".to_string(),
                col3: "#d97706".to_string(), // Filter Amber
                col3_text: "#ffffff".to_string(),
                col4: "#84cc16".to_string(), // Olive Analog
                col4_text: "#000000".to_string(),
                col5: "#ea580c".to_string(), // Multidrive Orange
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#7c2d12".to_string(),
                    "#f97316".to_string(),
                    "#1d4ed8".to_string(),
                    "#fef3c7".to_string(),
                ],
            },
        }
    }

    /// Korg MS-20 & Monologue (Industrial Laboratory Black, Bright White Silk, Amber LED)
    pub fn korg_ms20() -> Self {
        Self {
            id: "korg_ms20".to_string(),
            name: "Korg MS-20 Industrial".to_string(),
            manufacturer_badge: "KORG".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#111215".to_string(),
                card_bg: "rgba(255, 255, 255, 0.05)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#e2e8f0".to_string(),
                accent_primary: "#f59e0b".to_string(),
                col1: "#27272a".to_string(), // MS Patchbay Slate
                col1_text: "#ffffff".to_string(),
                col2: "#f59e0b".to_string(), // Filter Scream Amber
                col2_text: "#000000".to_string(),
                col3: "#10b981".to_string(), // Scope Trace Emerald
                col3_text: "#000000".to_string(),
                col4: "#3b82f6".to_string(), // Ring Mod Sky
                col4_text: "#ffffff".to_string(),
                col5: "#eab308".to_string(), // Banana Patch Cord Yellow
                col5_text: "#000000".to_string(),
                stripes: vec![
                    "#f59e0b".to_string(),
                    "#ffffff".to_string(),
                    "#10b981".to_string(),
                    "#27272a".to_string(),
                ],
            },
        }
    }

    /// Korg Triton / Trinity (Brushed Silver Platinum, Touchview Cyan, Indigo Badge)
    pub fn korg_triton() -> Self {
        Self {
            id: "korg_triton".to_string(),
            name: "Korg Triton Silver & Cyan".to_string(),
            manufacturer_badge: "KORG".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#141824".to_string(),
                card_bg: "rgba(0, 0, 0, 0.25)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#cffafe".to_string(),
                accent_primary: "#06b6d4".to_string(),
                col1: "#06b6d4".to_string(), // Touchview Cyan
                col1_text: "#000000".to_string(),
                col2: "#4f46e5".to_string(), // Triton Indigo
                col2_text: "#ffffff".to_string(),
                col3: "#10b981".to_string(), // Arp Emerald
                col3_text: "#000000".to_string(),
                col4: "#0284c7".to_string(), // FX Cobalt
                col4_text: "#ffffff".to_string(),
                col5: "#94a3b8".to_string(), // Brushed Platinum
                col5_text: "#000000".to_string(),
                stripes: vec![
                    "#06b6d4".to_string(),
                    "#4f46e5".to_string(),
                    "#10b981".to_string(),
                    "#94a3b8".to_string(),
                ],
            },
        }
    }

    /// Sequential Circuits Prophet-5 (Oiled Mahogany, Ruby Crimson, Obsidian Aluminum)
    pub fn sequential_prophet() -> Self {
        Self {
            id: "sequential_prophet".to_string(),
            name: "Prophet Mahogany & Ruby".to_string(),
            manufacturer_badge: "SEQUENTIAL".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#180f11".to_string(),
                card_bg: "rgba(0, 0, 0, 0.3)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#fecdd3".to_string(),
                accent_primary: "#b91c1c".to_string(),
                col1: "#b91c1c".to_string(), // Ruby Crimson LED
                col1_text: "#ffffff".to_string(),
                col2: "#78350f".to_string(), // African Mahogany Wood
                col2_text: "#ffffff".to_string(),
                col3: "#ea580c".to_string(), // Vintage Copper
                col3_text: "#ffffff".to_string(),
                col4: "#dc2626".to_string(), // Poly Mod Scarlet
                col4_text: "#ffffff".to_string(),
                col5: "#262626".to_string(), // Obsidian Faceplate
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#b91c1c".to_string(),
                    "#78350f".to_string(),
                    "#ea580c".to_string(),
                    "#262626".to_string(),
                ],
            },
        }
    }

    /// Waldorf Microwave & Q (Canary Yellow, Midnight Indigo, Acid Green)
    pub fn waldorf_microwave() -> Self {
        Self {
            id: "waldorf_microwave".to_string(),
            name: "Waldorf Electric Yellow".to_string(),
            manufacturer_badge: "WALDORF".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#14151a".to_string(),
                card_bg: "rgba(0, 0, 0, 0.25)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#fef08a".to_string(),
                accent_primary: "#eab308".to_string(),
                col1: "#eab308".to_string(), // Screaming Microwave Yellow
                col1_text: "#000000".to_string(),
                col2: "#1e3a8a".to_string(), // Midnight Blue Faceplate
                col2_text: "#ffffff".to_string(),
                col3: "#22c55e".to_string(), // Wavetable Green
                col3_text: "#000000".to_string(),
                col4: "#ef4444".to_string(), // Ruby Big Knob
                col4_text: "#ffffff".to_string(),
                col5: "#8b5cf6".to_string(), // Pulse Violet
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#eab308".to_string(),
                    "#1e3a8a".to_string(),
                    "#22c55e".to_string(),
                    "#ef4444".to_string(),
                ],
            },
        }
    }

    /// Oberheim OB-Xa / SEM (Classic Blue Pinstripes, Cream White, Tangerine)
    pub fn oberheim_sem() -> Self {
        Self {
            id: "oberheim_sem".to_string(),
            name: "Oberheim Classic Blue & Cream".to_string(),
            manufacturer_badge: "OBERHEIM".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#101622".to_string(),
                card_bg: "rgba(0, 0, 0, 0.25)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#bfdbfe".to_string(),
                accent_primary: "#2563eb".to_string(),
                col1: "#2563eb".to_string(), // Oberheim Blue Pinstripe
                col1_text: "#ffffff".to_string(),
                col2: "#f5f5f4".to_string(), // SEM Cream White
                col2_text: "#000000".to_string(),
                col3: "#f97316".to_string(), // Programmer Orange
                col3_text: "#000000".to_string(),
                col4: "#1d4ed8".to_string(), // Deep Indigo
                col4_text: "#ffffff".to_string(),
                col5: "#64748b".to_string(), // Steel Gray
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#2563eb".to_string(),
                    "#ffffff".to_string(),
                    "#2563eb".to_string(),
                    "#f97316".to_string(),
                ],
            },
        }
    }

    /// Akai Professional MPC (Vintage Studio Cream, Gray Pads, Bright Orange Backlight)
    pub fn akai_mpc() -> Self {
        Self {
            id: "akai_mpc".to_string(),
            name: "Akai MPC Roger Linn Cream".to_string(),
            manufacturer_badge: "AKAI PRO".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#19191c".to_string(),
                card_bg: "rgba(0, 0, 0, 0.25)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#fed7aa".to_string(),
                accent_primary: "#ea580c".to_string(),
                col1: "#ea580c".to_string(), // MPC Backlight Orange
                col1_text: "#ffffff".to_string(),
                col2: "#64748b".to_string(), // MPC Rubber Pad Gray
                col2_text: "#ffffff".to_string(),
                col3: "#e2e8f0".to_string(), // Classic MPC3000 Cream
                col3_text: "#000000".to_string(),
                col4: "#1e293b".to_string(), // Slate Chassis
                col4_text: "#ffffff".to_string(),
                col5: "#dc2626".to_string(), // Record Red
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#ea580c".to_string(),
                    "#64748b".to_string(),
                    "#e2e8f0".to_string(),
                    "#dc2626".to_string(),
                ],
            },
        }
    }

    /// Access Virus (Stealth Matte Black, Electric Blood Crimson, Dark Violet)
    pub fn access_virus() -> Self {
        Self {
            id: "access_virus".to_string(),
            name: "Access Virus Stealth Red".to_string(),
            manufacturer_badge: "ACCESS".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#120a0d".to_string(),
                card_bg: "rgba(0, 0, 0, 0.35)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#fecdd3".to_string(),
                accent_primary: "#e11d48".to_string(),
                col1: "#e11d48".to_string(), // Virus Blood Crimson
                col1_text: "#ffffff".to_string(),
                col2: "#7c3aed".to_string(), // TI Dark Violet
                col2_text: "#ffffff".to_string(),
                col3: "#f43f5e".to_string(), // Bright Red LED
                col3_text: "#ffffff".to_string(),
                col4: "#0f172a".to_string(), // Stealth Charcoal
                col4_text: "#ffffff".to_string(),
                col5: "#475569".to_string(), // Metal Knurling Slate
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#e11d48".to_string(),
                    "#7c3aed".to_string(),
                    "#f43f5e".to_string(),
                    "#1e293b".to_string(),
                ],
            },
        }
    }

    /// Novation (Deep Metallic Cyan, Fluorescent Blue, Neon Lime)
    pub fn novation_synth() -> Self {
        Self {
            id: "novation_synth".to_string(),
            name: "Novation Electric Cyan".to_string(),
            manufacturer_badge: "NOVATION".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#09171e".to_string(),
                card_bg: "rgba(0, 0, 0, 0.25)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#a5f3fc".to_string(),
                accent_primary: "#06b6d4".to_string(),
                col1: "#06b6d4".to_string(), // Bass Station Cyan
                col1_text: "#000000".to_string(),
                col2: "#84cc16".to_string(), // Neon Lime Peak
                col2_text: "#000000".to_string(),
                col3: "#2563eb".to_string(), // Supernova Royal Blue
                col3_text: "#ffffff".to_string(),
                col4: "#0284c7".to_string(), // Sky Blue
                col4_text: "#ffffff".to_string(),
                col5: "#6366f1".to_string(), // Indigo
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#06b6d4".to_string(),
                    "#84cc16".to_string(),
                    "#2563eb".to_string(),
                    "#0284c7".to_string(),
                ],
            },
        }
    }

    /// Classic Windows 8 Cobalt Blue theme
    pub fn windows_8_cobalt() -> Self {
        Self {
            id: "win8_cobalt".to_string(),
            name: "Windows 8 Cobalt".to_string(),
            manufacturer_badge: "MODERN".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#001e54".to_string(),
                card_bg: "rgba(0, 0, 0, 0.2)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#bfdbfe".to_string(),
                accent_primary: "#0078d7".to_string(),
                col1: "#0050ef".to_string(), // Cobalt Blue
                col1_text: "#ffffff".to_string(),
                col2: "#00aba9".to_string(), // Modern Teal
                col2_text: "#ffffff".to_string(),
                col3: "#6a00ff".to_string(), // Modern Indigo
                col3_text: "#ffffff".to_string(),
                col4: "#d80073".to_string(), // Modern Magenta
                col4_text: "#ffffff".to_string(),
                col5: "#a4c400".to_string(), // Modern Lime
                col5_text: "#000000".to_string(),
                stripes: vec![
                    "#0050ef".to_string(),
                    "#00aba9".to_string(),
                    "#6a00ff".to_string(),
                    "#d80073".to_string(),
                    "#a4c400".to_string(),
                ],
            },
        }
    }
}

/// Intelligent chromatic resolver that maps any synth manufacturer and model to its authentic hardware palette
pub struct HardwarePaletteResolver;

impl HardwarePaletteResolver {
    pub fn resolve(manufacturer: &str, model: &str) -> MetroTheme {
        let mfg_lower = manufacturer.to_lowercase();
        let model_lower = model.to_lowercase();

        // 1. Specific iconic model matching
        if mfg_lower.contains("roland") {
            if model_lower.contains("808") || model_lower.contains("909") {
                return MetroTheme::roland_tr_808();
            }
            return MetroTheme::juno_106();
        }

        if mfg_lower.contains("yamaha") {
            return MetroTheme::yamaha_dx7();
        }

        if mfg_lower.contains("clavia") || mfg_lower.contains("nord") {
            return MetroTheme::nord_lead();
        }

        if mfg_lower.contains("e-mu") || mfg_lower.contains("emu") {
            return MetroTheme::emu_orbit();
        }

        if mfg_lower.contains("casio") {
            return MetroTheme::casio_cz();
        }

        if mfg_lower.contains("moog") {
            return MetroTheme::moog_vintage();
        }

        if mfg_lower.contains("korg") {
            if model_lower.contains("ms-20") || model_lower.contains("ms20") || model_lower.contains("monologue") {
                return MetroTheme::korg_ms20();
            }
            return MetroTheme::korg_triton();
        }

        if mfg_lower.contains("sequential") || mfg_lower.contains("dave smith") || model_lower.contains("prophet") {
            return MetroTheme::sequential_prophet();
        }

        if mfg_lower.contains("waldorf") {
            return MetroTheme::waldorf_microwave();
        }

        if mfg_lower.contains("oberheim") {
            return MetroTheme::oberheim_sem();
        }

        if mfg_lower.contains("akai") {
            return MetroTheme::akai_mpc();
        }

        if mfg_lower.contains("access") || model_lower.contains("virus") {
            return MetroTheme::access_virus();
        }

        if mfg_lower.contains("novation") {
            return MetroTheme::novation_synth();
        }

        // Default fallback: classic Windows 8 Cobalt Modern
        let mut def = MetroTheme::windows_8_cobalt();
        def.manufacturer_badge = manufacturer.to_uppercase();
        def
    }
}
