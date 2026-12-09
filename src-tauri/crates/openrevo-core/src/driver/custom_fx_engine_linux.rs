//! Linux custom BRFX engine stub (phase 1).
//!
//! The Rhai scripting engine is portable, but the render pipeline needs the
//! ITE HID streamer. Until phase 2 the script store is kept in memory.

use parking_lot::RwLock;
use std::sync::OnceLock;

pub struct CustomFxEngine {
    active_name: RwLock<String>,
    active_text: RwLock<String>,
    active_script: RwLock<Option<String>>,
}

static GLOBAL_CUSTOM_FX_ENGINE: OnceLock<CustomFxEngine> = OnceLock::new();

pub fn get_custom_fx_engine() -> &'static CustomFxEngine {
    GLOBAL_CUSTOM_FX_ENGINE.get_or_init(CustomFxEngine::new)
}

impl Default for CustomFxEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl CustomFxEngine {
    pub fn new() -> Self {
        Self {
            active_name: RwLock::new(String::new()),
            active_text: RwLock::new(String::new()),
            active_script: RwLock::new(None),
        }
    }

    pub fn has_active_script(&self) -> bool {
        self.active_script.read().is_some()
    }

    pub fn get_active_name(&self) -> String {
        self.active_name.read().clone()
    }

    pub fn set_active_text(&self, text: &str) {
        *self.active_text.write() = text.to_string();
    }

    pub fn get_active_text(&self) -> String {
        self.active_text.read().clone()
    }

    pub fn load_script(&self, name: &str, content: &str) -> Result<(), String> {
        *self.active_name.write() = name.to_string();
        *self.active_script.write() = Some(content.to_string());
        Ok(())
    }

    pub fn clear_script(&self) {
        *self.active_name.write() = String::new();
        *self.active_script.write() = None;
    }
}
