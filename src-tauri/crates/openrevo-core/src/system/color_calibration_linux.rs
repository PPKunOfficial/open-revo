//! Linux color calibration stubs.
//!
//! ICC profile application is Windows WCS/mscms specific. The UI can still read
//! an empty state and the built-in profile list in phase 2.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ColorProfileItem {
    pub id: String,
    pub name: String,
    pub file_name: String,
    pub is_builtin: bool,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ColorCalibrationState {
    pub enabled: bool,
    pub active_profile_id: String,
    pub active_profile_name: String,
    pub profiles: Vec<ColorProfileItem>,
    pub monitor_name: String,
    pub hdr_active: bool,
    pub current_device_name: String,
    pub monitors: Vec<crate::system::display::DisplayMonitor>,
}

fn state_for_device(device_name: Option<&str>) -> ColorCalibrationState {
    let monitors = crate::system::display::get_all_monitors();
    let current_device_name = device_name
        .map(|s| s.to_string())
        .or_else(|| {
            monitors
                .iter()
                .find(|m| m.is_internal)
                .map(|m| m.device_name.clone())
        })
        .unwrap_or_default();

    ColorCalibrationState {
        enabled: false,
        active_profile_id: "std_srgb".to_string(),
        active_profile_name: "sRGB".to_string(),
        profiles: vec![ColorProfileItem {
            id: "std_srgb".to_string(),
            name: "sRGB".to_string(),
            file_name: "sRGB.icm".to_string(),
            is_builtin: true,
            description: "Standard sRGB profile".to_string(),
        }],
        monitor_name: current_device_name.clone(),
        hdr_active: false,
        current_device_name,
        monitors,
    }
}

pub fn get_color_calibration_state(target_dev: Option<&str>) -> ColorCalibrationState {
    state_for_device(target_dev)
}

pub fn apply_profile_for_device(device_name: &str, _profile_id: &str) -> Result<ColorCalibrationState, String> {
    Ok(state_for_device(Some(device_name)))
}

pub fn set_calibration_enabled_for_device(device_name: &str, _enable: bool) -> Result<ColorCalibrationState, String> {
    Ok(state_for_device(Some(device_name)))
}

pub fn import_custom_icc(_file_name: &str, _file_bytes: &[u8]) -> Result<ColorProfileItem, String> {
    Err("ICC profile import is not implemented on Linux yet".to_string())
}

pub fn delete_custom_icc(_profile_id: &str, _device_name: Option<&str>) -> Result<(), String> {
    Ok(())
}
