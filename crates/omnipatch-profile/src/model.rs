use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PresetEntry {
    Simple(String),
    Detailed {
        #[serde(default, alias = "program", alias = "number")]
        index: Option<u32>,
        name: String,
        #[serde(default)]
        category: Option<String>,
        #[serde(default)]
        full_name: Option<String>,
    },
}

impl PresetEntry {
    pub fn display_name(&self) -> &str {
        match self {
            PresetEntry::Simple(s) => s,
            PresetEntry::Detailed { full_name, name, .. } => {
                full_name.as_deref().unwrap_or(name)
            }
        }
    }

    pub fn category_name(&self) -> Option<&str> {
        match self {
            PresetEntry::Simple(_) => None,
            PresetEntry::Detailed { category, .. } => category.as_deref(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BankDef {
    Simple(String),
    Detailed {
        name: String,
        #[serde(default, rename = "type")]
        bank_type: Option<String>,
        #[serde(default)]
        size: Option<u32>,
    },
}

impl BankDef {
    pub fn display_label(&self) -> String {
        match self {
            BankDef::Simple(s) => s.clone(),
            BankDef::Detailed { name, bank_type, size } => {
                match (bank_type.as_deref(), size) {
                    (Some(t), Some(sz)) => format!("{name} ({sz} {t})"),
                    (None, Some(sz)) => format!("{name} ({sz})"),
                    (Some(t), None) => format!("{name} ({t})"),
                    (None, None) => name.clone(),
                }
            }
        }
    }

    pub fn name(&self) -> &str {
        match self {
            BankDef::Simple(s) => s.as_str(),
            BankDef::Detailed { name, .. } => name.as_str(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceProfile {
    #[serde(alias = "model")]
    pub name: String,
    pub manufacturer: String,
    #[serde(default, alias = "type")]
    pub category: String,
    #[serde(default, alias = "year")]
    pub release_year: Option<u32>,

    #[serde(default)]
    pub device_class: Option<String>,

    #[serde(default)]
    pub hardware: Option<HashMap<String, serde_yaml::Value>>,

    #[serde(default)]
    pub voice_architecture: Option<HashMap<String, serde_yaml::Value>>,

    #[serde(default)]
    pub midi: MidiConfig,

    #[serde(default)]
    pub midi_specs: Option<HashMap<String, serde_yaml::Value>>,

    #[serde(default)]
    pub sysex: Option<serde_yaml::Value>,

    #[serde(default)]
    pub control_protocol: Option<String>,

    #[serde(default)]
    pub ui_theme: Option<HashMap<String, serde_yaml::Value>>,

    #[serde(default)]
    pub banks: Vec<BankDef>,

    #[serde(default)]
    pub parameters: Vec<ParameterDef>,

    #[serde(alias = "bank_presets")]
    #[serde(default)]
    pub factory_presets: Option<HashMap<String, Vec<PresetEntry>>>,
}

impl DeviceProfile {
    pub fn parameter_edit_format(&self) -> Option<&str> {
        self.sysex.as_ref().and_then(|val| {
            val.get("parameter_edit_format").and_then(|v| v.as_str())
        })
    }

    pub fn checksum_type(&self) -> &str {
        self.sysex.as_ref()
            .and_then(|val| val.get("checksum").and_then(|v| v.as_str()))
            .unwrap_or("none")
    }

    pub fn default_device_id(&self) -> u8 {
        self.midi.device_id.unwrap_or(0)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MidiConfig {
    #[serde(default)]
    pub manufacturer_id: Option<serde_yaml::Value>,
    #[serde(default)]
    pub device_id: Option<u8>,
    #[serde(default)]
    pub model_id: Option<serde_yaml::Value>,
    #[serde(default)]
    pub channel: Option<u8>,
    #[serde(default)]
    pub bank_select: Option<serde_yaml::Value>,
    #[serde(default)]
    pub program_change: Option<serde_yaml::Value>,
    #[serde(default)]
    pub cc_map: Option<HashMap<String, u8>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParameterDef {
    pub id: String,
    pub name: String,

    #[serde(default, alias = "section", alias = "group")]
    pub page: Option<String>,

    #[serde(default)]
    pub index: Option<u32>,

    #[serde(default)]
    pub cc: Option<u8>,

    #[serde(default)]
    pub nrpn: Option<u16>,

    #[serde(default, alias = "address")]
    pub sysex_addr: Option<String>,

    #[serde(default)]
    pub param_id: Option<u32>,

    #[serde(rename = "type")]
    #[serde(default)]
    pub param_type: Option<String>,

    #[serde(default)]
    pub widget: Option<String>,

    #[serde(default)]
    pub min: Option<i32>,

    #[serde(default)]
    pub max: Option<i32>,

    #[serde(default)]
    pub range: Option<Vec<i32>>,

    #[serde(default)]
    pub default: Option<serde_yaml::Value>,

    #[serde(default)]
    pub unit: Option<String>,

    #[serde(default)]
    pub options: Option<serde_yaml::Value>,
}

impl ParameterDef {
    /// Returns the effective minimum integer value across both `min:` and `range: [min, max]` formats.
    pub fn effective_min(&self) -> i32 {
        self.min
            .or_else(|| self.range.as_ref().and_then(|r| r.first().copied()))
            .unwrap_or(0)
    }

    /// Returns the effective maximum integer value across both `max:` and `range: [min, max]` formats.
    pub fn effective_max(&self) -> i32 {
        self.max
            .or_else(|| self.range.as_ref().and_then(|r| r.get(1).copied()))
            .unwrap_or(127)
    }

    /// Returns the effective default integer if present.
    pub fn default_i32(&self) -> Option<i32> {
        let val = self.default.as_ref()?;
        if let Some(n) = val.as_i64() {
            return Some(n as i32);
        }
        if let Some(b) = val.as_bool() {
            return Some(if b { 1 } else { 0 });
        }
        if let Some(s) = val.as_str() {
            if let Ok(n) = s.trim().parse::<i32>() {
                return Some(n);
            }
        }
        None
    }

    /// Returns the effective default string label (for enum/option parameters).
    pub fn default_str(&self) -> Option<&str> {
        self.default.as_ref()?.as_str()
    }

    /// Returns normalized string option labels when `options` is a sequence.
    pub fn option_labels(&self) -> Vec<String> {
        let Some(opts_val) = self.options.as_ref() else {
            return Vec::new();
        };
        let Some(seq) = opts_val.as_sequence() else {
            return Vec::new();
        };
        seq.iter()
            .filter_map(|item| {
                if let Some(s) = item.as_str() {
                    Some(s.to_string())
                } else if let Some(n) = item.as_i64() {
                    Some(n.to_string())
                } else {
                    item.as_bool().map(|b| if b { "On" } else { "Off" }.to_string())
                }
            })
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParameterType {
    Linear,
    Enum,
    Logarithmic,
    Bipolar,
}
