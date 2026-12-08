use std::collections::HashMap;
use std::fs;
use std::path::Path;
use thiserror::Error;

use crate::model::{DeviceProfile, PresetEntry};

#[derive(Error, Debug)]
pub enum ProfileError {
    #[error("I/O error reading device file: {0}")]
    Io(#[from] std::io::Error),
    #[error("YAML parse error in device profile '{path}': {source}")]
    Yaml {
        path: String,
        source: serde_yaml::Error,
    },
}

#[derive(Default)]
pub struct ProfileRegistry {
    pub profiles: HashMap<String, DeviceProfile>,
}

/// Normalize a device name for case/punctuation-insensitive matching
fn normalize_name(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect()
}

/// Parse companion `factory_presets.json` supporting all 3 catalog formats:
/// 1. Flat array of preset objects (`[{"bank": "...", "name": "...", ...}]`)
/// 2. Object with `"banks"` array (`{"banks": [{"name": "...", "patches": [...]}]}`)
/// 3. Direct map of bank name to preset list (`{"Bank A": [...]}`)
fn parse_factory_presets_json(json_str: &str) -> Option<HashMap<String, Vec<PresetEntry>>> {
    let val: serde_json::Value = serde_json::from_str(json_str).ok()?;
    let mut banks: HashMap<String, Vec<PresetEntry>> = HashMap::new();

    match val {
        serde_json::Value::Array(items) => {
            for (idx, item) in items.into_iter().enumerate() {
                match item {
                    serde_json::Value::Object(ref map) => {
                        let bank = map
                            .get("bank")
                            .and_then(|v| v.as_str())
                            .unwrap_or("Factory ROM")
                            .to_string();
                        let name = map
                            .get("name")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| format!("Preset #{}", idx + 1));
                        let index = map
                            .get("program")
                            .or_else(|| map.get("number"))
                            .or_else(|| map.get("index"))
                            .and_then(|v| v.as_u64())
                            .map(|n| n as u32);
                        let category = map
                            .get("category")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string());
                        let full_name = map
                            .get("full_name")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string());

                        banks.entry(bank).or_default().push(PresetEntry::Detailed {
                            index,
                            name,
                            category,
                            full_name,
                        });
                    }
                    serde_json::Value::String(s) => {
                        banks
                            .entry("Factory ROM".to_string())
                            .or_default()
                            .push(PresetEntry::Simple(s));
                    }
                    _ => {}
                }
            }
        }
        serde_json::Value::Object(mut obj) => {
            if let Some(serde_json::Value::Array(bank_list)) = obj.remove("banks") {
                for bank_val in bank_list {
                    if let serde_json::Value::Object(bmap) = bank_val {
                        let b_name = bmap
                            .get("name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("Factory ROM")
                            .to_string();
                        if let Some(serde_json::Value::Array(patches)) = bmap.get("patches") {
                            for (idx, p) in patches.iter().enumerate() {
                                if let Ok(entry) = serde_json::from_value::<PresetEntry>(p.clone()) {
                                    banks.entry(b_name.clone()).or_default().push(entry);
                                } else if let Some(name) = p.get("name").and_then(|v| v.as_str()) {
                                    banks.entry(b_name.clone()).or_default().push(
                                        PresetEntry::Detailed {
                                            index: Some(idx as u32),
                                            name: name.to_string(),
                                            category: p
                                                .get("category")
                                                .and_then(|v| v.as_str())
                                                .map(|s| s.to_string()),
                                            full_name: None,
                                        },
                                    );
                                }
                            }
                        }
                    }
                }
            } else {
                for (bank_name, items_val) in obj {
                    if let Ok(entries) = serde_json::from_value::<Vec<PresetEntry>>(items_val) {
                        banks.insert(bank_name, entries);
                    }
                }
            }
        }
        _ => return None,
    }

    if banks.is_empty() {
        None
    } else {
        Some(banks)
    }
}

impl ProfileRegistry {
    pub fn new() -> Self {
        Self {
            profiles: HashMap::new(),
        }
    }

    /// Load a single .yaml device profile from path
    pub fn load_file<P: AsRef<Path>>(&mut self, path: P) -> Result<String, ProfileError> {
        let p = path.as_ref();
        let content = fs::read_to_string(p)?;
        let mut profile: DeviceProfile =
            serde_yaml::from_str(&content).map_err(|e| ProfileError::Yaml {
                path: p.display().to_string(),
                source: e,
            })?;

        // If factory_presets is empty, check for companion factory_presets.json in the same directory
        if profile.factory_presets.is_none() {
            if let Some(parent) = p.parent() {
                let presets_path = parent.join("factory_presets.json");
                if presets_path.is_file() {
                    if let Ok(json_str) = fs::read_to_string(&presets_path) {
                        profile.factory_presets = parse_factory_presets_json(&json_str);
                    }
                }
            }
        }

        let name = profile.name.clone();
        self.profiles.insert(name.clone(), profile);
        Ok(name)
    }

    /// Recursively load all .yaml files in a directory and any subdirectories
    pub fn load_dir<P: AsRef<Path>>(&mut self, dir: P) -> Result<usize, ProfileError> {
        let mut count = 0;
        self.load_dir_recursive(dir.as_ref(), &mut count)?;
        Ok(count)
    }

    fn load_dir_recursive(&mut self, dir: &Path, count: &mut usize) -> Result<(), ProfileError> {
        if dir.is_dir() {
            let mut entries: Vec<_> = fs::read_dir(dir)?.filter_map(|e| e.ok()).collect();
            entries.sort_by_key(|e| e.path());
            for entry in entries {
                let path = entry.path();
                if path.is_dir() {
                    self.load_dir_recursive(&path, count)?;
                } else if path.extension().and_then(|ext| ext.to_str()) == Some("yaml") {
                    match self.load_file(&path) {
                        Ok(_) => *count += 1,
                        Err(e) => {
                            log::warn!("Failed loading profile from {:?}: {}", path, e);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    pub fn get(&self, name: &str) -> Option<&DeviceProfile> {
        self.profiles.get(name)
    }

    /// Deterministically find a device profile by exact, case-insensitive, or normalized name
    pub fn find_by_name(&self, query: &str) -> Option<&DeviceProfile> {
        if let Some(exact) = self.profiles.get(query) {
            return Some(exact);
        }

        let sorted = self.all();
        let q_lower = query.to_lowercase();
        if let Some(ci) = sorted.iter().find(|p| p.name.to_lowercase() == q_lower) {
            return Some(ci);
        }

        let q_norm = normalize_name(query);
        if q_norm.is_empty() {
            return None;
        }

        // Prefer exact normalized match (or manufacturer + name normalized match)
        if let Some(exact_norm) = sorted.iter().find(|p| {
            normalize_name(&p.name) == q_norm
                || normalize_name(&format!("{} {}", p.manufacturer, p.name)) == q_norm
        }) {
            return Some(exact_norm);
        }

        // Fall back to deterministic substring match (preferring profiles whose name contains the query)
        if let Some(sub) = sorted.iter().find(|p| {
            normalize_name(&p.name).contains(&q_norm)
                || normalize_name(&format!("{} {}", p.manufacturer, p.name)).contains(&q_norm)
        }) {
            return Some(sub);
        }

        sorted
            .into_iter()
            .find(|p| q_norm.contains(&normalize_name(&p.name)))
    }

    /// Return all loaded profiles sorted deterministically by manufacturer, then name
    pub fn list(&self) -> Vec<&DeviceProfile> {
        let mut items: Vec<&DeviceProfile> = self.profiles.values().collect();
        items.sort_by(|a, b| {
            a.manufacturer
                .to_lowercase()
                .cmp(&b.manufacturer.to_lowercase())
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        items
    }

    pub fn all(&self) -> Vec<&DeviceProfile> {
        self.list()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_all_three_preset_json_shapes() {
        let flat_list = r#"[
            {"bank": "Bank A", "program": 0, "name": "Warm Pad", "category": "PAD"},
            {"bank": "Bank B", "program": 1, "name": "Acid Lead", "category": "LEAD"}
        ]"#;
        let parsed = parse_factory_presets_json(flat_list).unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed["Bank A"][0].display_name(), "Warm Pad");

        let banks_dict = r#"{"banks": [
            {"name": "ROM 1", "patches": [{"number": 1, "name": "Piano", "category": "KEY"}]}
        ]}"#;
        let parsed2 = parse_factory_presets_json(banks_dict).unwrap();
        assert_eq!(parsed2["ROM 1"][0].display_name(), "Piano");

        let direct_map = r#"{"Preset A": ["01: Strings", "02: Brass"]}"#;
        let parsed3 = parse_factory_presets_json(direct_map).unwrap();
        assert_eq!(parsed3["Preset A"].len(), 2);
        assert_eq!(parsed3["Preset A"][0].display_name(), "01: Strings");
    }
}
