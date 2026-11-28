use serde::{Deserialize, Serialize};
use std::collections::HashMap;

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
    // =========================================================================
    // ROLAND MODELS
    // =========================================================================

    /// Roland Juno-106: Charcoal body, iconic 5-stripe rainbow, flame orange DCO, blue VCF
    pub fn juno_106() -> Self {
        Self {
            id: "roland_juno_106".to_string(),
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

    /// Roland TB-303 Bassline: Silver metallic chrome foil, acid ruby red LEDs, slate knobs
    pub fn tb_303() -> Self {
        Self {
            id: "roland_tb_303".to_string(),
            name: "TB-303 Silver Acid".to_string(),
            manufacturer_badge: "ROLAND".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#18181b".to_string(),
                card_bg: "rgba(0, 0, 0, 0.35)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#cbd5e1".to_string(),
                accent_primary: "#ef4444".to_string(),
                col1: "#94a3b8".to_string(), // Silver Aluminum VCO
                col1_text: "#000000".to_string(),
                col2: "#dc2626".to_string(), // Acid Filter Red
                col2_text: "#ffffff".to_string(),
                col3: "#f59e0b".to_string(), // Accent Amber
                col3_text: "#000000".to_string(),
                col4: "#334155".to_string(), // Step Sequencer Slate
                col4_text: "#ffffff".to_string(),
                col5: "#64748b".to_string(), // Tempo Gray
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#ef4444".to_string(),
                    "#cbd5e1".to_string(),
                    "#475569".to_string(),
                    "#dc2626".to_string(),
                ],
            },
        }
    }

    /// Roland TR-808 Rhythm Composer: Signature 16-step red, orange, yellow, cream keys
    pub fn tr_808() -> Self {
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

    /// Roland TR-909: Bone cream gray chassis, cherry buttons, orange LED tempo display
    pub fn tr_909() -> Self {
        Self {
            id: "roland_tr_909".to_string(),
            name: "TR-909 Bone & Cherry".to_string(),
            manufacturer_badge: "ROLAND".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#1c1917".to_string(),
                card_bg: "rgba(0, 0, 0, 0.25)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#e7e5e4".to_string(),
                accent_primary: "#f97316".to_string(),
                col1: "#e7e5e4".to_string(), // 909 Bone Gray
                col1_text: "#000000".to_string(),
                col2: "#991b1b".to_string(), // 909 Cherry Red Button
                col2_text: "#ffffff".to_string(),
                col3: "#f97316".to_string(), // 909 Orange 7-Seg LED
                col3_text: "#000000".to_string(),
                col4: "#44403c".to_string(), // 909 Dark Slate Knobs
                col4_text: "#ffffff".to_string(),
                col5: "#292524".to_string(), // 909 Bottom Rim
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#991b1b".to_string(),
                    "#f97316".to_string(),
                    "#e7e5e4".to_string(),
                    "#44403c".to_string(),
                ],
            },
        }
    }

    /// Roland Jupiter-8: Multi-color buttons in yellow, green, orange, and blue on dark metal
    pub fn jupiter_8() -> Self {
        Self {
            id: "roland_jupiter_8".to_string(),
            name: "Jupiter-8 Multi-Color".to_string(),
            manufacturer_badge: "ROLAND".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#10141d".to_string(),
                card_bg: "rgba(0, 0, 0, 0.25)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#bfdbfe".to_string(),
                accent_primary: "#2563eb".to_string(),
                col1: "#eab308".to_string(), // JP-8 Yellow
                col1_text: "#000000".to_string(),
                col2: "#16a34a".to_string(), // JP-8 Forest Green
                col2_text: "#ffffff".to_string(),
                col3: "#ea580c".to_string(), // JP-8 Orange
                col3_text: "#ffffff".to_string(),
                col4: "#2563eb".to_string(), // JP-8 Royal Blue
                col4_text: "#ffffff".to_string(),
                col5: "#334155".to_string(), // Dark Aluminum
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#eab308".to_string(),
                    "#16a34a".to_string(),
                    "#ea580c".to_string(),
                    "#2563eb".to_string(),
                ],
            },
        }
    }

    /// Roland JD-800: Industrial black slider workstation, orange LED sliders, cyan buttons
    pub fn jd_800() -> Self {
        Self {
            id: "roland_jd_800".to_string(),
            name: "JD-800 Slider Matrix".to_string(),
            manufacturer_badge: "ROLAND".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#0f0f12".to_string(),
                card_bg: "rgba(255, 255, 255, 0.04)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#fed7aa".to_string(),
                accent_primary: "#ff6b00".to_string(),
                col1: "#ff6b00".to_string(), // Slider LED Orange
                col1_text: "#000000".to_string(),
                col2: "#06b6d4".to_string(), // Palette Cyan
                col2_text: "#000000".to_string(),
                col3: "#7c3aed".to_string(), // TVF Violet
                col3_text: "#ffffff".to_string(),
                col4: "#22c55e".to_string(), // TVA Green
                col4_text: "#000000".to_string(),
                col5: "#27272a".to_string(), // Industrial Black Metal
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#ff6b00".to_string(),
                    "#06b6d4".to_string(),
                    "#7c3aed".to_string(),
                    "#22c55e".to_string(),
                ],
            },
        }
    }

    /// Roland D-50: 80s dark graphite LA synth, turquoise LCD screen, warm gold branding
    pub fn d_50() -> Self {
        Self {
            id: "roland_d_50".to_string(),
            name: "D-50 Linear LA".to_string(),
            manufacturer_badge: "ROLAND".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#131518".to_string(),
                card_bg: "rgba(0, 0, 0, 0.25)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#99f6e4".to_string(),
                accent_primary: "#0d9488".to_string(),
                col1: "#0d9488".to_string(), // D-50 Turquoise LCD
                col1_text: "#000000".to_string(),
                col2: "#d97706".to_string(), // Roland Gold Logo
                col2_text: "#ffffff".to_string(),
                col3: "#475569".to_string(), // Upper/Lower Tone Slate
                col3_text: "#ffffff".to_string(),
                col4: "#2563eb".to_string(), // Chase Play Blue
                col4_text: "#ffffff".to_string(),
                col5: "#1e293b".to_string(), // Matte Graphite Body
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#0d9488".to_string(),
                    "#d97706".to_string(),
                    "#475569".to_string(),
                    "#2563eb".to_string(),
                ],
            },
        }
    }

    // =========================================================================
    // YAMAHA MODELS
    // =========================================================================

    /// Yamaha DX7-II / DX7: Dark olive green body, jade teal membrane buttons, algorithm purple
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

    /// Yamaha AN1x: Screaming ultramarine blue chassis, fluorescent orange mod wheel, cyan LEDs
    pub fn yamaha_an1x() -> Self {
        Self {
            id: "yamaha_an1x".to_string(),
            name: "AN1x Ultramarine VA".to_string(),
            manufacturer_badge: "YAMAHA".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#0f1c3f".to_string(), // Ultramarine Chassis
                card_bg: "rgba(0, 0, 0, 0.25)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#fed7aa".to_string(),
                accent_primary: "#fb923c".to_string(),
                col1: "#1e40af".to_string(), // Deep Ultramarine Body
                col1_text: "#ffffff".to_string(),
                col2: "#fb923c".to_string(), // Wheel Orange
                col2_text: "#000000".to_string(),
                col3: "#22d3ee".to_string(), // Cyan LED
                col3_text: "#000000".to_string(),
                col4: "#4f46e5".to_string(), // Control Matrix Indigo
                col4_text: "#ffffff".to_string(),
                col5: "#3b82f6".to_string(), // Ribbon Sky Blue
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#1e40af".to_string(),
                    "#fb923c".to_string(),
                    "#22d3ee".to_string(),
                    "#4f46e5".to_string(),
                ],
            },
        }
    }

    /// Yamaha CS-80: Two-tone cream/black, bright red and blue rocker paddles, green ribbon
    pub fn yamaha_cs80() -> Self {
        Self {
            id: "yamaha_cs80".to_string(),
            name: "CS-80 Polyphonic Rocker".to_string(),
            manufacturer_badge: "YAMAHA".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#151515".to_string(),
                card_bg: "rgba(255, 255, 255, 0.04)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#fed7aa".to_string(),
                accent_primary: "#dc2626".to_string(),
                col1: "#dc2626".to_string(), // Red Rocker Paddle
                col1_text: "#ffffff".to_string(),
                col2: "#2563eb".to_string(), // Blue Rocker Paddle
                col2_text: "#ffffff".to_string(),
                col3: "#f5f5f4".to_string(), // Cream Faceplate
                col3_text: "#000000".to_string(),
                col4: "#15803d".to_string(), // Green Ribbon Controller
                col4_text: "#ffffff".to_string(),
                col5: "#ca8a04".to_string(), // Brass Preset Ochre
                col5_text: "#000000".to_string(),
                stripes: vec![
                    "#dc2626".to_string(),
                    "#2563eb".to_string(),
                    "#f5f5f4".to_string(),
                    "#15803d".to_string(),
                ],
            },
        }
    }

    /// Yamaha SY77 / SY99: RCM hybrid, deep navy slate, emerald backlit LCD, purple accents
    pub fn yamaha_sy77() -> Self {
        Self {
            id: "yamaha_sy77".to_string(),
            name: "SY77 RCM Hybrid".to_string(),
            manufacturer_badge: "YAMAHA".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#0f172a".to_string(),
                card_bg: "rgba(0, 0, 0, 0.25)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#a7f3d0".to_string(),
                accent_primary: "#10b981".to_string(),
                col1: "#10b981".to_string(), // Emerald Big LCD
                col1_text: "#000000".to_string(),
                col2: "#6366f1".to_string(), // AFM Purple
                col2_text: "#ffffff".to_string(),
                col3: "#0284c7".to_string(), // AWM2 Blue
                col3_text: "#ffffff".to_string(),
                col4: "#f59e0b".to_string(), // Vector Wheel Amber
                col4_text: "#000000".to_string(),
                col5: "#334155".to_string(), // Pro Slate Chassis
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#10b981".to_string(),
                    "#6366f1".to_string(),
                    "#0284c7".to_string(),
                    "#f59e0b".to_string(),
                ],
            },
        }
    }

    // =========================================================================
    // KORG MODELS
    // =========================================================================

    /// Korg MS-20: Industrial lab black steel, bright white silk-screen patchbay, amber LEDs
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

    /// Korg Wavestation: Dark graphite body, cobalt vector joystick, wave sequence green LCD
    pub fn korg_wavestation() -> Self {
        Self {
            id: "korg_wavestation".to_string(),
            name: "Wavestation Vector Wave".to_string(),
            manufacturer_badge: "KORG".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#0c1220".to_string(),
                card_bg: "rgba(0, 0, 0, 0.3)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#bae6fd".to_string(),
                accent_primary: "#2563eb".to_string(),
                col1: "#1d4ed8".to_string(), // Vector Joystick Blue
                col1_text: "#ffffff".to_string(),
                col2: "#22c55e".to_string(), // Wave Sequence Green LCD
                col2_text: "#000000".to_string(),
                col3: "#8b5cf6".to_string(), // Multi-Wave Purple
                col3_text: "#ffffff".to_string(),
                col4: "#0284c7".to_string(), // Wave Rom Cyan
                col4_text: "#ffffff".to_string(),
                col5: "#334155".to_string(), // Dark Slate Chassis
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#1d4ed8".to_string(),
                    "#22c55e".to_string(),
                    "#8b5cf6".to_string(),
                    "#0284c7".to_string(),
                ],
            },
        }
    }

    /// Korg Triton / Trinity: Brushed platinum silver aluminum, TouchView cyan, indigo badges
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

    /// Korg M1: Matte black 80s AI workstation, bright emerald green LCD, scarlet accents
    pub fn korg_m1() -> Self {
        Self {
            id: "korg_m1".to_string(),
            name: "M1 AI Workstation".to_string(),
            manufacturer_badge: "KORG".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#121214".to_string(),
                card_bg: "rgba(255, 255, 255, 0.05)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#a7f3d0".to_string(),
                accent_primary: "#10b981".to_string(),
                col1: "#10b981".to_string(), // M1 Emerald Screen
                col1_text: "#000000".to_string(),
                col2: "#dc2626".to_string(), // Scarlet Number Key
                col2_text: "#ffffff".to_string(),
                col3: "#3b82f6".to_string(), // Joystick Pitch Blue
                col3_text: "#ffffff".to_string(),
                col4: "#d97706".to_string(), // Korg Gold Print
                col4_text: "#ffffff".to_string(),
                col5: "#27272a".to_string(), // Stealth Matte Black
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#10b981".to_string(),
                    "#dc2626".to_string(),
                    "#3b82f6".to_string(),
                    "#27272a".to_string(),
                ],
            },
        }
    }

    /// Korg microKORG: Vintage beige champagne chassis, dark wood cheeks, ruby 3-digit LED
    pub fn korg_microkorg() -> Self {
        Self {
            id: "korg_microkorg".to_string(),
            name: "microKORG Champagne & Wood".to_string(),
            manufacturer_badge: "KORG".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#241f1c".to_string(),
                card_bg: "rgba(0, 0, 0, 0.25)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#fef3c7".to_string(),
                accent_primary: "#dc2626".to_string(),
                col1: "#d4ceb8".to_string(), // Champagne Body
                col1_text: "#000000".to_string(),
                col2: "#78350f".to_string(), // Dark Wood Cheeks
                col2_text: "#ffffff".to_string(),
                col3: "#dc2626".to_string(), // Ruby 3-Digit Display
                col3_text: "#ffffff".to_string(),
                col4: "#22c55e".to_string(), // Vocoder Green
                col4_text: "#000000".to_string(),
                col5: "#1c1917".to_string(), // Rotary Matrix Black
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#d4ceb8".to_string(),
                    "#78350f".to_string(),
                    "#dc2626".to_string(),
                    "#22c55e".to_string(),
                ],
            },
        }
    }

    // =========================================================================
    // MOOG MODELS
    // =========================================================================

    /// Moog Minimoog Model D: Appalachian walnut wood, brushed aluminum, red/blue rockers
    pub fn moog_minimoog() -> Self {
        Self {
            id: "moog_minimoog".to_string(),
            name: "Minimoog Model D Walnut".to_string(),
            manufacturer_badge: "MOOG".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#1c120c".to_string(), // Dark Walnut
                card_bg: "rgba(0, 0, 0, 0.3)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#fed7aa".to_string(),
                accent_primary: "#ea580c".to_string(),
                col1: "#cbd5e1".to_string(), // Brushed Aluminum
                col1_text: "#000000".to_string(),
                col2: "#1e40af".to_string(), // Blue Rocker Switch
                col2_text: "#ffffff".to_string(),
                col3: "#dc2626".to_string(), // Red Rocker Switch
                col3_text: "#ffffff".to_string(),
                col4: "#78350f".to_string(), // Oiled Walnut Wood
                col4_text: "#ffffff".to_string(),
                col5: "#ea580c".to_string(), // Warm Ladder Filter
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#78350f".to_string(),
                    "#cbd5e1".to_string(),
                    "#1e40af".to_string(),
                    "#dc2626".to_string(),
                ],
            },
        }
    }

    /// Moog Subsequent 37: Industrial steel, glowing tangerine/amber backlit wheels, multidrive
    pub fn moog_subsequent_37() -> Self {
        Self {
            id: "moog_subsequent_37".to_string(),
            name: "Subsequent 37 Tangerine".to_string(),
            manufacturer_badge: "MOOG".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#141416".to_string(),
                card_bg: "rgba(0, 0, 0, 0.3)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#fed7aa".to_string(),
                accent_primary: "#f97316".to_string(),
                col1: "#f97316".to_string(), // Tangerine Backlit Wheels
                col1_text: "#000000".to_string(),
                col2: "#dc2626".to_string(), // Multidrive Distortion
                col2_text: "#ffffff".to_string(),
                col3: "#2563eb".to_string(), // Blue Parameter Button
                col3_text: "#ffffff".to_string(),
                col4: "#eab308".to_string(), // Ladder Filter Amber
                col4_text: "#000000".to_string(),
                col5: "#27272a".to_string(), // Industrial Black Steel
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#f97316".to_string(),
                    "#dc2626".to_string(),
                    "#2563eb".to_string(),
                    "#27272a".to_string(),
                ],
            },
        }
    }

    // =========================================================================
    // SEQUENTIAL / DSI MODELS
    // =========================================================================

    /// Sequential Prophet-5: Hand-finished African mahogany, obsidian faceplate, ruby LEDs
    pub fn sequential_prophet_5() -> Self {
        Self {
            id: "sequential_prophet_5".to_string(),
            name: "Prophet-5 Mahogany & Ruby".to_string(),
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

    /// Sequential Pro-One: Heavy-duty textured black ABS, cherry red and white rocker switches
    pub fn sequential_pro_one() -> Self {
        Self {
            id: "sequential_pro_one".to_string(),
            name: "Pro-One Monophonic Cherry".to_string(),
            manufacturer_badge: "SEQUENTIAL".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#121214".to_string(),
                card_bg: "rgba(255, 255, 255, 0.05)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#fecdd3".to_string(),
                accent_primary: "#dc2626".to_string(),
                col1: "#dc2626".to_string(), // Cherry Red Rocker
                col1_text: "#ffffff".to_string(),
                col2: "#f5f5f4".to_string(), // White Rocker
                col2_text: "#000000".to_string(),
                col3: "#ea580c".to_string(), // Sequencer Amber
                col3_text: "#000000".to_string(),
                col4: "#3b82f6".to_string(), // LFO Pulse Blue
                col4_text: "#ffffff".to_string(),
                col5: "#262626".to_string(), // Textured ABS Black
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#dc2626".to_string(),
                    "#f5f5f4".to_string(),
                    "#ea580c".to_string(),
                    "#262626".to_string(),
                ],
            },
        }
    }

    // =========================================================================
    // WALDORF MODELS
    // =========================================================================

    /// Waldorf Microwave I / II: Screaming electric canary yellow faceplate, midnight indigo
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

    /// Waldorf Blofeld: Clinical pure white chassis, icy blue OLED, stainless steel knobs
    pub fn waldorf_blofeld() -> Self {
        Self {
            id: "waldorf_blofeld".to_string(),
            name: "Blofeld Clinical White".to_string(),
            manufacturer_badge: "WALDORF".to_string(),
            mode: VibrancyMode::SurfaceLight,
            palette: MetroPalette {
                page_bg: "#f8fafc".to_string(),
                card_bg: "#ffffff".to_string(),
                text_primary: "#0f172a".to_string(),
                text_secondary: "#0284c7".to_string(),
                accent_primary: "#0284c7".to_string(),
                col1: "#0284c7".to_string(), // Icy Blue OLED
                col1_text: "#ffffff".to_string(),
                col2: "#64748b".to_string(), // Stainless Steel Dial
                col2_text: "#ffffff".to_string(),
                col3: "#f59e0b".to_string(), // Sample Wave Amber
                col3_text: "#000000".to_string(),
                col4: "#10b981".to_string(), // Comb Filter Emerald
                col4_text: "#ffffff".to_string(),
                col5: "#0f172a".to_string(), // Pure Minimal Slate
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#0284c7".to_string(),
                    "#64748b".to_string(),
                    "#0f172a".to_string(),
                    "#f8fafc".to_string(),
                ],
            },
        }
    }

    // =========================================================================
    // ACCESS MUSIC
    // =========================================================================

    /// Access Virus TI / TI2: Stealth matte black brushed metal, blood-red display, purple mode
    pub fn access_virus() -> Self {
        Self {
            id: "access_virus_ti".to_string(),
            name: "Virus TI Stealth Red".to_string(),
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

    // =========================================================================
    // CLAVIA NORD
    // =========================================================================

    /// Clavia Nord Lead 2X / 3 / 4: Screaming fire-engine red, coral salmon, stone pitch stick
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

    // =========================================================================
    // E-MU SYSTEMS MODELS
    // =========================================================================

    /// E-MU Orbit-3 / XL-1: Radioactive neon yellow/chartreuse faceplate, rave purple, cyan
    pub fn emu_orbit() -> Self {
        Self {
            id: "emu_orbit_3".to_string(),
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

    /// E-MU Planet Phatt: Royal hip-hop violet, burnished gold lettering, urban cyan LEDs
    pub fn emu_planet_phatt() -> Self {
        Self {
            id: "emu_planet_phatt".to_string(),
            name: "Planet Phatt Royal Violet".to_string(),
            manufacturer_badge: "E-MU".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#1a0b2e".to_string(),
                card_bg: "rgba(0, 0, 0, 0.3)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#fde68a".to_string(),
                accent_primary: "#f59e0b".to_string(),
                col1: "#581c87".to_string(), // Royal Violet Faceplate
                col1_text: "#ffffff".to_string(),
                col2: "#f59e0b".to_string(), // Burnished Gold Text
                col2_text: "#000000".to_string(),
                col3: "#06b6d4".to_string(), // Urban Cyan LED
                col3_text: "#000000".to_string(),
                col4: "#9333ea".to_string(), // Deep Purple Filter
                col4_text: "#ffffff".to_string(),
                col5: "#3b0764".to_string(), // Sub-Bass Plum
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#581c87".to_string(),
                    "#f59e0b".to_string(),
                    "#06b6d4".to_string(),
                    "#9333ea".to_string(),
                ],
            },
        }
    }

    // =========================================================================
    // CASIO MODELS
    // =========================================================================

    /// Casio CZ-101 / CZ-1: Casio royal blue chassis, red graphic lines, canary yellow keys
    pub fn casio_cz() -> Self {
        Self {
            id: "casio_cz_101".to_string(),
            name: "Casio CZ Tri-Color".to_string(),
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

    /// Casio RZ-1: Dark industrial charcoal, mint green sampling pads, cyan trigger buttons
    pub fn casio_rz_1() -> Self {
        Self {
            id: "casio_rz_1".to_string(),
            name: "RZ-1 Sampling Pad Charcoal".to_string(),
            manufacturer_badge: "CASIO".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#18181b".to_string(),
                card_bg: "rgba(0, 0, 0, 0.3)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#a7f3d0".to_string(),
                accent_primary: "#10b981".to_string(),
                col1: "#10b981".to_string(), // Mint Green Sampling Pad
                col1_text: "#000000".to_string(),
                col2: "#06b6d4".to_string(), // Cyan Trigger Key
                col2_text: "#000000".to_string(),
                col3: "#f59e0b".to_string(), // Amber Rec LED
                col3_text: "#000000".to_string(),
                col4: "#3f3f46".to_string(), // Drum Slate Pad
                col4_text: "#ffffff".to_string(),
                col5: "#27272a".to_string(), // Dark Chassis
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#10b981".to_string(),
                    "#06b6d4".to_string(),
                    "#f59e0b".to_string(),
                    "#27272a".to_string(),
                ],
            },
        }
    }

    // =========================================================================
    // ENSONIQ MODELS
    // =========================================================================

    /// Ensoniq Fizmo: Famous "Chameleon" color-shifting purple/blue chassis, turquoise knobs
    pub fn ensoniq_fizmo() -> Self {
        Self {
            id: "ensoniq_fizmo".to_string(),
            name: "Fizmo Chameleon Transwave".to_string(),
            manufacturer_badge: "ENSONIQ".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#160a2b".to_string(), // Chameleon Purple
                card_bg: "rgba(0, 0, 0, 0.3)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#99f6e4".to_string(),
                accent_primary: "#2dd4bf".to_string(),
                col1: "#4c1d95".to_string(), // Iridescent Purple Body
                col1_text: "#ffffff".to_string(),
                col2: "#2dd4bf".to_string(), // Turquoise Transwave Knob
                col2_text: "#000000".to_string(),
                col3: "#facc15".to_string(), // FIZ Graphic Yellow
                col3_text: "#000000".to_string(),
                col4: "#0284c7".to_string(), // Shifting Sky Blue
                col4_text: "#ffffff".to_string(),
                col5: "#db2777".to_string(), // Resonant Pink
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#4c1d95".to_string(),
                    "#2dd4bf".to_string(),
                    "#facc15".to_string(),
                    "#0284c7".to_string(),
                ],
            },
        }
    }

    // =========================================================================
    // NOVATION MODELS
    // =========================================================================

    /// Novation Bass Station II: Deep metallic cyan anodized body, neon lime mod wheels
    pub fn novation_bass_station() -> Self {
        Self {
            id: "novation_bass_station".to_string(),
            name: "Bass Station Anodized Cyan".to_string(),
            manufacturer_badge: "NOVATION".to_string(),
            mode: VibrancyMode::SolidColor,
            palette: MetroPalette {
                page_bg: "#081b24".to_string(),
                card_bg: "rgba(0, 0, 0, 0.25)".to_string(),
                text_primary: "#ffffff".to_string(),
                text_secondary: "#bef264".to_string(),
                accent_primary: "#06b6d4".to_string(),
                col1: "#06b6d4".to_string(), // Anodized Cyan
                col1_text: "#000000".to_string(),
                col2: "#84cc16".to_string(), // Neon Lime Wheel
                col2_text: "#000000".to_string(),
                col3: "#2563eb".to_string(), // Sub-Osc Royal Blue
                col3_text: "#ffffff".to_string(),
                col4: "#0f172a".to_string(), // Pitch Black Rubber Pad
                col4_text: "#ffffff".to_string(),
                col5: "#475569".to_string(), // Filter Dial Slate
                col5_text: "#ffffff".to_string(),
                stripes: vec![
                    "#06b6d4".to_string(),
                    "#84cc16".to_string(),
                    "#2563eb".to_string(),
                    "#0f172a".to_string(),
                ],
            },
        }
    }

    // =========================================================================
    // AKAI PROFESSIONAL
    // =========================================================================

    /// Akai MPC3000 / MPC60: Classic Roger Linn studio cream-gray chassis, dark rubber pads
    pub fn akai_mpc3000() -> Self {
        Self {
            id: "akai_mpc3000".to_string(),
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

    // =========================================================================
    // OBERHEIM MODELS
    // =========================================================================

    /// Oberheim OB-Xa / OB-8: Dark graphite with horizontal royal blue pinstripes, cream SEM
    pub fn oberheim_ob_xa() -> Self {
        Self {
            id: "oberheim_ob_xa".to_string(),
            name: "Oberheim OB-Xa Blue Pinstripe".to_string(),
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

    // =========================================================================
    // FALLBACK MODERN WINDOWS 8 THEME
    // =========================================================================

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

/// Intelligent chromatic resolver that maps each individual synthesizer model to its tailored physical hardware palette
pub struct HardwarePaletteResolver;

impl HardwarePaletteResolver {
    /// Resolves the exact tailored palette for a given manufacturer and model name
    pub fn resolve(manufacturer: &str, model: &str) -> MetroTheme {
        let mfg = manufacturer.to_lowercase();
        let mdl = model.to_lowercase();

        // ---------------------------------------------------------------------
        // 1. EXACT MODEL-SPECIFIC MATCHING
        // ---------------------------------------------------------------------

        // Roland specific models
        if mfg.contains("roland") {
            if mdl.contains("303") {
                return MetroTheme::tb_303();
            }
            if mdl.contains("808") {
                return MetroTheme::tr_808();
            }
            if mdl.contains("909") {
                return MetroTheme::tr_909();
            }
            if mdl.contains("jupiter") {
                return MetroTheme::jupiter_8();
            }
            if mdl.contains("jd-800") || mdl.contains("jd800") {
                return MetroTheme::jd_800();
            }
            if mdl.contains("d-50") || mdl.contains("d50") || mdl.contains("d-05") {
                return MetroTheme::d_50();
            }
            return MetroTheme::juno_106(); // Default Juno Rainbow for Roland analog
        }

        // Yamaha specific models
        if mfg.contains("yamaha") {
            if mdl.contains("an1x") || mdl.contains("cs2x") {
                return MetroTheme::yamaha_an1x();
            }
            if mdl.contains("cs-80") || mdl.contains("cs80") {
                return MetroTheme::yamaha_cs80();
            }
            if mdl.contains("sy77") || mdl.contains("sy99") || mdl.contains("sy85") {
                return MetroTheme::yamaha_sy77();
            }
            return MetroTheme::yamaha_dx7(); // Default DX FM Teal
        }

        // Korg specific models
        if mfg.contains("korg") {
            if mdl.contains("ms-20") || mdl.contains("ms20") || mdl.contains("monologue") {
                return MetroTheme::korg_ms20();
            }
            if mdl.contains("wavestation") {
                return MetroTheme::korg_wavestation();
            }
            if mdl.contains("microkorg") {
                return MetroTheme::korg_microkorg();
            }
            if mdl.contains("m1") || mdl.contains("01/w") || mdl.contains("t1") {
                return MetroTheme::korg_m1();
            }
            return MetroTheme::korg_triton(); // Default Triton Silver & Cyan
        }

        // Moog specific models
        if mfg.contains("moog") {
            if mdl.contains("subsequent") || mdl.contains("sub 37") || mdl.contains("sub 25") {
                return MetroTheme::moog_subsequent_37();
            }
            return MetroTheme::moog_minimoog();
        }

        // Sequential / Dave Smith specific models
        if mfg.contains("sequential") || mfg.contains("dave smith") {
            if mdl.contains("pro-one") || mdl.contains("pro one") || mdl.contains("pro-3") {
                return MetroTheme::sequential_pro_one();
            }
            return MetroTheme::sequential_prophet_5();
        }

        // Waldorf specific models
        if mfg.contains("waldorf") {
            if mdl.contains("blofeld") {
                return MetroTheme::waldorf_blofeld();
            }
            return MetroTheme::waldorf_microwave();
        }

        // E-MU Systems specific models
        if mfg.contains("e-mu") || mfg.contains("emu") {
            if mdl.contains("planet phatt") || mdl.contains("phatt") {
                return MetroTheme::emu_planet_phatt();
            }
            return MetroTheme::emu_orbit();
        }

        // Casio specific models
        if mfg.contains("casio") {
            if mdl.contains("rz-1") || mdl.contains("rz1") {
                return MetroTheme::casio_rz_1();
            }
            return MetroTheme::casio_cz();
        }

        // Ensoniq specific models
        if mfg.contains("ensoniq") {
            if mdl.contains("fizmo") {
                return MetroTheme::ensoniq_fizmo();
            }
        }

        // Novation specific models
        if mfg.contains("novation") {
            if mdl.contains("bass station") || mdl.contains("circuit") {
                return MetroTheme::novation_bass_station();
            }
        }

        // Akai specific models
        if mfg.contains("akai") {
            if mdl.contains("mpc") {
                return MetroTheme::akai_mpc3000();
            }
        }

        // Oberheim specific models
        if mfg.contains("oberheim") {
            return MetroTheme::oberheim_ob_xa();
        }

        // Access Music
        if mfg.contains("access") || mdl.contains("virus") {
            return MetroTheme::access_virus();
        }

        // Clavia / Nord
        if mfg.contains("clavia") || mfg.contains("nord") {
            return MetroTheme::nord_lead();
        }

        // ---------------------------------------------------------------------
        // 2. FALLBACK MODERN THEME
        // ---------------------------------------------------------------------
        let mut def = MetroTheme::windows_8_cobalt();
        def.manufacturer_badge = manufacturer.to_uppercase();
        def
    }

    /// Resolves a theme, allowing custom profile properties to override specific colors
    pub fn resolve_with_custom(
        manufacturer: &str,
        model: &str,
        custom_overrides: Option<&HashMap<String, serde_json::Value>>,
    ) -> MetroTheme {
        let mut theme = Self::resolve(manufacturer, model);

        if let Some(map) = custom_overrides {
            if let Some(val) = map.get("col1").and_then(|v| v.as_str()) {
                theme.palette.col1 = val.to_string();
            }
            if let Some(val) = map.get("col2").and_then(|v| v.as_str()) {
                theme.palette.col2 = val.to_string();
            }
            if let Some(val) = map.get("col3").and_then(|v| v.as_str()) {
                theme.palette.col3 = val.to_string();
            }
            if let Some(val) = map.get("col4").and_then(|v| v.as_str()) {
                theme.palette.col4 = val.to_string();
            }
            if let Some(val) = map.get("col5").and_then(|v| v.as_str()) {
                theme.palette.col5 = val.to_string();
            }
            if let Some(val) = map.get("page_bg").and_then(|v| v.as_str()) {
                theme.palette.page_bg = val.to_string();
            }
            if let Some(val) = map.get("accent_primary").and_then(|v| v.as_str()) {
                theme.palette.accent_primary = val.to_string();
            }
        }

        theme
    }
}
