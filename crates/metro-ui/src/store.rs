use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Dynamic value types supported by the Metro UI parameter store
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ParamValue {
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Text(String),
    IntList(Vec<i64>),
}

impl ParamValue {
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            ParamValue::Integer(v) => Some(*v),
            ParamValue::Float(v) => Some(*v as i64),
            ParamValue::Boolean(b) => Some(if *b { 1 } else { 0 }),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            ParamValue::Boolean(b) => Some(*b),
            ParamValue::Integer(v) => Some(*v != 0),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            ParamValue::Text(s) => Some(s.as_str()),
            _ => None,
        }
    }
}

/// Reactive parameter store that can be shared across UI renderers and audio/MIDI engines
#[derive(Debug, Clone, Default)]
pub struct ParameterStore {
    state: Arc<RwLock<HashMap<String, ParamValue>>>,
}

impl ParameterStore {
    pub fn new() -> Self {
        Self {
            state: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn set(&self, param_id: &str, value: ParamValue) {
        if let Ok(mut map) = self.state.write() {
            map.insert(param_id.to_string(), value);
        }
    }

    pub fn set_i64(&self, param_id: &str, value: i64) {
        self.set(param_id, ParamValue::Integer(value));
    }

    pub fn set_bool(&self, param_id: &str, value: bool) {
        self.set(param_id, ParamValue::Boolean(value));
    }

    pub fn get(&self, param_id: &str) -> Option<ParamValue> {
        self.state.read().ok().and_then(|map| map.get(param_id).cloned())
    }

    pub fn get_i64(&self, param_id: &str) -> Option<i64> {
        self.get(param_id).and_then(|v| v.as_i64())
    }

    pub fn get_bool(&self, param_id: &str) -> Option<bool> {
        self.get(param_id).and_then(|v| v.as_bool())
    }

    pub fn export_json(&self) -> String {
        if let Ok(map) = self.state.read() {
            serde_json::to_string_pretty(&*map).unwrap_or_else(|_| "{}".to_string())
        } else {
            "{}".to_string()
        }
    }

    pub fn import_json(&self, json_str: &str) -> anyhow::Result<()> {
        let incoming: HashMap<String, ParamValue> = serde_json::from_str(json_str)?;
        if let Ok(mut map) = self.state.write() {
            for (k, v) in incoming {
                map.insert(k, v);
            }
        }
        Ok(())
    }

    /// Captures an immutable snapshot of all parameter values (used for Compare A/B & Undo).
    pub fn snapshot(&self) -> HashMap<String, ParamValue> {
        self.state.read().map(|m| m.clone()).unwrap_or_default()
    }

    /// Restores a previously captured snapshot of parameter values.
    pub fn restore_snapshot(&self, snap: &HashMap<String, ParamValue>) {
        if let Ok(mut map) = self.state.write() {
            *map = snap.clone();
        }
    }

    /// Resets all parameters in the given `MetroHub` back to their profile default values (Init Patch).
    pub fn reset_from_hub(&self, hub: &crate::layout::MetroHub) {
        if let Ok(mut map) = self.state.write() {
            for col in &hub.columns {
                for p in &col.parameters {
                    match &p.widget {
                        crate::widget::WidgetType::Slider { min, .. } => {
                            let val = p.default_value.as_i64().unwrap_or(*min);
                            map.insert(p.id.clone(), ParamValue::Integer(val));
                        }
                        crate::widget::WidgetType::Toggle { .. }
                        | crate::widget::WidgetType::Footswitch { .. } => {
                            let val = p.default_value.as_bool().unwrap_or(false);
                            map.insert(p.id.clone(), ParamValue::Boolean(val));
                        }
                        crate::widget::WidgetType::SegmentGroup { options }
                        | crate::widget::WidgetType::RoutingMatrix { topologies: options } => {
                            let val = p
                                .default_value
                                .as_str()
                                .map(str::to_string)
                                .or_else(|| options.first().cloned())
                                .unwrap_or_default();
                            map.insert(p.id.clone(), ParamValue::Text(val));
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    /// Musical patch randomization for every editable parameter in a `MetroHub` using a deterministic seed.
    pub fn randomize_from_hub(&self, hub: &crate::layout::MetroHub, seed: u64) {
        let mut s = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut next_u64 = || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };
        if let Ok(mut map) = self.state.write() {
            for col in &hub.columns {
                for p in &col.parameters {
                    let id_low = p.id.to_lowercase();
                    // Keep master volume/output safe so randomization doesn't mute or blast audio
                    if id_low.contains("master") || id_low == "level" || id_low == "vca_level" {
                        continue;
                    }
                    match &p.widget {
                        crate::widget::WidgetType::Slider { min, max, .. } => {
                            let span = (*max - *min).max(1) as u64;
                            let val = *min + (next_u64() % (span + 1)) as i64;
                            map.insert(p.id.clone(), ParamValue::Integer(val));
                        }
                        crate::widget::WidgetType::Toggle { .. } => {
                            map.insert(p.id.clone(), ParamValue::Boolean((next_u64() & 1) == 1));
                        }
                        crate::widget::WidgetType::SegmentGroup { options }
                            if !options.is_empty() =>
                        {
                            let idx = (next_u64() as usize) % options.len();
                            map.insert(p.id.clone(), ParamValue::Text(options[idx].clone()));
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}
