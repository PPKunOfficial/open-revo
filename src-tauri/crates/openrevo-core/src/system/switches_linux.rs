//! Linux device-switch stubs (phase 1).
//!
//! Phase 2 will map these to rfkill, PipeWire/WirePlumber, udev and libinput.

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct QuickSwitchesState {
    pub wifi: bool,
    pub bluetooth: bool,
    pub touchpad: bool,
    pub camera: bool,
    pub mic: bool,
    pub osd: bool,
    pub win_key: bool,
    pub fn_lock: bool,
    pub keep_awake: bool,
}

pub fn get_switches_state() -> QuickSwitchesState {
    QuickSwitchesState::default()
}

pub fn turn_off_screen() -> Result<(), String> {
    Err("Screen-off is not implemented on Linux yet".to_string())
}

pub fn set_win_key_locked(_locked: bool) {}

pub fn set_keep_awake(_enabled: bool) {}

pub fn has_ec_device_switches() -> bool {
    false
}

pub fn set_switch(_switch_name: &str, _enable: bool) -> Result<bool, String> {
    Err("Device switches are not implemented on Linux yet".to_string())
}

pub mod audio {
    pub fn set_microphone_state(_enabled: bool) -> Result<(), String> {
        Err("Microphone switch is not implemented on Linux yet".to_string())
    }
}

pub mod radio {
    pub fn set_wifi_radio_state_native(_enabled: bool) -> Result<(), String> {
        Err("Wi-Fi rfkill control is not implemented on Linux yet".to_string())
    }

    pub fn set_native_bluetooth_radio_state(_enabled: bool) -> Result<(), String> {
        Err("Bluetooth rfkill control is not implemented on Linux yet".to_string())
    }
}

pub mod touchpad {
    pub fn write_ptp_registry_enabled(_enabled: bool) {}

    pub fn set_touchpad_enabled(_enabled: bool) -> Result<(), String> {
        Err("Touchpad switching is not implemented on Linux yet".to_string())
    }
}

pub mod camera {
    pub fn set_camera_enabled(_enabled: bool) -> Result<(), String> {
        Err("Camera switching is not implemented on Linux yet".to_string())
    }
}

pub mod watcher {
    pub fn start_switch_watcher() {}
}
