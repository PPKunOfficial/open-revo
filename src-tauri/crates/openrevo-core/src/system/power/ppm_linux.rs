//! Linux PPM stubs.
//!
//! `powercfg` is Windows-only. Linux power tuning is handled through the EC
//! (PL1/PL2/PL4/TCC) and optionally power-profiles-daemon in phase 2.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowsPowerScheme {
    pub guid: String,
    pub name: String,
    pub is_active: bool,
}

pub fn get_windows_power_schemes() -> Result<Vec<WindowsPowerScheme>, String> {
    Ok(Vec::new())
}

pub fn set_active_windows_power_scheme(_guid: &str) -> Result<(), String> {
    Err("Windows power schemes are not available on Linux".to_string())
}

pub fn apply_sleep_guard_option(_option: &str, _enable: bool) -> Result<(), String> {
    Ok(())
}

pub fn apply_all_sleep_guard(_enable: bool) {}

pub fn restore_official_power_plan() -> Result<String, String> {
    Err("Windows power schemes are not available on Linux".to_string())
}

pub fn deep_unlock_cpu_frequency() -> Result<(), String> {
    Err("Windows CPU frequency unlock is not available on Linux".to_string())
}

pub fn decode_ansi_or_utf8(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).to_string()
}
