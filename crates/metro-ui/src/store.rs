use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};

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

/// Reactive parameter store that can be shared across UI renderers and audio/MIDI engines.
///
/// Tracks UI-originated edits in a separate `pending_tx` queue while [`Self::set_from_midi`]
/// applies incoming hardware updates silently to prevent MIDI echo / feedback loops.
#[derive(Debug, Clone, Default)]
pub struct ParameterStore {
    state: Arc<RwLock<HashMap<String, ParamValue>>>,
    pending_tx: Arc<Mutex<Vec<(String, ParamValue)>>>,
}

impl ParameterStore {
    pub fn new() -> Self {
        Self {
            state: Arc::new(RwLock::new(HashMap::new())),
            pending_tx: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Sets a parameter from the UI and enqueues an outgoing MIDI transmission if the value changed.
    pub fn set(&self, param_id: &str, value: ParamValue) {
        let changed = if let Ok(mut map) = self.state.write() {
            let prev = map.get(param_id);
            let is_diff = prev != Some(&value);
            map.insert(param_id.to_string(), value.clone());
            is_diff
        } else {
            false
        };
        if changed {
            if let Ok(mut q) = self.pending_tx.lock() {
                // Coalesce repeated drags of the same parameter within one frame
                if let Some(existing) = q.iter_mut().rev().find(|(id, _)| id == param_id) {
                    existing.1 = value;
                } else {
                    q.push((param_id.to_string(), value));
                }
            }
        }
    }

    /// Applies an incoming hardware MIDI/SysEx parameter update without re-triggering MIDI TX.
    pub fn set_from_midi(&self, param_id: &str, value: ParamValue) {
        if let Ok(mut map) = self.state.write() {
            map.insert(param_id.to_string(), value);
        }
    }

    /// Drains all UI-initiated parameter edits waiting to be transmitted to connected MIDI hardware.
    pub fn drain_pending_tx(&self) -> Vec<(String, ParamValue)> {
        self.pending_tx
            .lock()
            .map(|mut q| std::mem::take(&mut *q))
            .unwrap_or_default()
    }

    /// Clears any queued outgoing parameter edits (e.g. after loading a new device profile).
    pub fn clear_pending_tx(&self) {
        if let Ok(mut q) = self.pending_tx.lock() {
            q.clear();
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
