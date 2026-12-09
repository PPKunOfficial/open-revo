//! Linux BetterRGB streamer stubs (phase 1).
//!
//! The Windows streamer drives the ITE HID device through hid.dll. On Linux the
//! UI can still store its preset; actual per-key streaming lands in phase 2.

use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamerParams {
    pub enabled: bool,
    pub effect: u8,
    pub fps: u32,
    pub brightness_pct: u8,
    pub speed: u8,
    pub direction: u8,
    pub color_hex: String,
}

impl Default for StreamerParams {
    fn default() -> Self {
        Self {
            enabled: false,
            effect: 1,
            fps: 30,
            brightness_pct: 75,
            speed: 5,
            direction: 0,
            color_hex: "#6366F1".to_string(),
        }
    }
}

pub struct IteStreamerController {
    params: Mutex<StreamerParams>,
}

impl IteStreamerController {
    pub fn new() -> Self {
        Self { params: Mutex::new(StreamerParams::default()) }
    }

    pub fn probe_exists() -> bool {
        false
    }

    pub fn invalidate_probe_cache() {}

    pub fn init_from_saved_config() {}

    pub fn is_running(&self) -> bool {
        false
    }

    pub fn get_params(&self) -> StreamerParams {
        self.params.lock().map(|p| p.clone()).unwrap_or_default()
    }

    pub fn update_params(&self, new_params: StreamerParams) {
        if let Ok(mut params) = self.params.lock() {
            *params = new_params;
        }
    }

    pub fn set_fps(&self, fps: u32) {
        if let Ok(mut params) = self.params.lock() {
            params.fps = fps;
        }
    }

    pub fn suspend_for_sleep(&self) {}

    pub fn set_unsupported(&self, _unsupported: bool) {}

    pub fn turn_off(&self) {}

    pub fn resume_after_wake(&self) {}

    pub fn apply_hardware(&self, _params: StreamerParams) {}

    pub fn handover_to_hardware_on_exit(&self) {}
}

static GLOBAL_STREAMER: OnceLock<Arc<IteStreamerController>> = OnceLock::new();

pub fn get_global_streamer() -> Arc<IteStreamerController> {
    GLOBAL_STREAMER
        .get_or_init(|| Arc::new(IteStreamerController::new()))
        .clone()
}
