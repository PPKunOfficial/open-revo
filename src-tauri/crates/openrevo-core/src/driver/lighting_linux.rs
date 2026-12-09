//! Linux lighting stubs (phase 1).
//!
//! ITE 8291/8297 USB-HID lighting will be ported to hidraw in phase 2.
//! The shared preset types remain fully functional so config round-trips work.

#[path = "lighting/types.rs"]
pub mod types;

pub use types::*;
pub use crate::hal::vault::ite::*;

use parking_lot::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, OnceLock};

use crate::driver::wmi_ec::{
    wmi_read_ec, wmi_write_ec, ADDR_BACKLIGHT_WHITE, ADDR_RGB_BLUE, ADDR_RGB_CONTROL,
    ADDR_RGB_GREEN, ADDR_RGB_RED, ADDR_TRIGGER_BYTE,
};

pub type SharedIteLightingManager = Arc<IteLightingManager>;

/// Placeholder for a USB-HID lighting device (phase 2).
pub struct IteLightingDevice;

impl IteLightingDevice {
    pub fn open(_vid: u16, _pid: u16, _target_usage: u16) -> Option<Self> {
        None
    }

    pub fn open_with_pids(_vid: u16, _pids: &[u16], _target_usage: u16) -> Option<Self> {
        None
    }
}

pub struct IteLightingManager {
    pub state: Mutex<LightingPresetState>,
    pub is_sleeping: AtomicBool,
}

static GLOBAL_LIGHTING: OnceLock<SharedIteLightingManager> = OnceLock::new();

impl Default for IteLightingManager {
    fn default() -> Self {
        Self::new()
    }
}

impl IteLightingManager {
    pub fn new() -> Self {
        let cfg = crate::system::config::load_config();
        Self {
            state: Mutex::new(cfg.lighting),
            is_sleeping: AtomicBool::new(false),
        }
    }

    pub fn probe_four_zone_keyboard_exists() -> bool {
        false
    }

    pub fn probe_keyboard_device_exists() -> bool {
        false
    }

    pub fn probe_lightbar_device_exists() -> bool {
        false
    }

    pub fn probe_hinge_device_exists() -> bool {
        false
    }

    pub fn probe_ec_hinge_supported() -> bool {
        false
    }

    pub fn probe_usb_logo_supported() -> bool {
        false
    }

    pub fn is_ec_logo_supported() -> bool {
        false
    }

    pub fn is_ec_lightbar_supported() -> bool {
        false
    }

    pub fn open_hid_device(vid: u16, pid: u16, target_usage: u16) -> Option<IteLightingDevice> {
        IteLightingDevice::open(vid, pid, target_usage)
    }

    pub fn open_hid_device_with_pids(
        vid: u16,
        pids: &[u16],
        target_usage: u16,
    ) -> Option<IteLightingDevice> {
        IteLightingDevice::open_with_pids(vid, pids, target_usage)
    }

    pub fn refresh_devices(&self) {}

    pub fn invalidate_devices(&self) {}

    pub fn restore_all(&self) {}

    pub fn resume_after_wake(&self) {}

    pub fn turn_off_all(&self) {}

    pub fn handover_logo_on_exit() {}

    pub fn has_four_zone_keyboard_device(&self) -> bool {
        false
    }

    pub fn has_perkey_keyboard_device(&self) -> bool {
        false
    }

    pub fn has_usb_base_lightbar(&self) -> bool {
        false
    }

    pub fn apply_keyboard(
        &self,
        enabled: bool,
        effect: u8,
        brightness_idx: u8,
        speed_idx: u8,
        _direction_idx: u8,
        color_hex: &str,
    ) -> bool {
        let contract = crate::system::model_engine::get_active_lighting_contract();
        if contract.keyboard_type == "SingleZone" || contract.keyboard_type == "SingleZone_RGB" {
            return self.apply_single_zone_ec(enabled, effect, brightness_idx, speed_idx, color_hex);
        }
        if contract.keyboard_type == "MonochromeWhite" || contract.keyboard_type == "SingleColor" {
            return self.apply_monochrome_white_ec(enabled, brightness_idx);
        }
        false
    }

    pub fn apply_four_zone_keyboard(
        &self,
        enabled: bool,
        effect: u8,
        brightness_idx: u8,
        speed_idx: u8,
        _direction_idx: u8,
        color_hex: &str,
        _zone_colors: Option<&[String; 4]>,
    ) -> bool {
        // The Linux MVP exposes the EC single-zone path only. USB 4-zone HID
        // control arrives with the hidraw backend in phase 2.
        let contract = crate::system::model_engine::get_active_lighting_contract();
        if contract.keyboard_type == "SingleZone" || contract.keyboard_type == "SingleZone_RGB" {
            self.apply_single_zone_ec(enabled, effect, brightness_idx, speed_idx, color_hex)
        } else {
            false
        }
    }

    /// Apply Monochrome White Backlight level directly via motherboard EC.
    pub fn apply_monochrome_white_ec(&self, enabled: bool, brightness_idx: u8) -> bool {
        self.is_sleeping.store(false, std::sync::atomic::Ordering::SeqCst);

        let hal = crate::hal::get_hardware_driver();
        if hal.kind() != crate::hal::DriverKind::TongfangAcpi {
            let lvl = if enabled { brightness_idx } else { 0 };
            return hal.set_monochrome_backlight(lvl).is_ok();
        }

        let cur_val = wmi_read_ec(ADDR_BACKLIGHT_WHITE).unwrap_or(0);

        if !enabled || brightness_idx == 0 {
            let target = cur_val | 0x02;
            let ok = wmi_write_ec(ADDR_BACKLIGHT_WHITE, target);
            if let Some(cur_trigger_byte) = wmi_read_ec(ADDR_TRIGGER_BYTE) {
                let _ = wmi_write_ec(ADDR_TRIGGER_BYTE, cur_trigger_byte | 0x20);
            }
            crate::log_info!(
                "LIGHTING",
                "Monochrome white backlight disabled (EC=0x{:02X}) -> ok={}",
                target,
                ok
            );
            return ok;
        }

        let level_step = match brightness_idx {
            1 => 0x20,
            _ => 0x40,
        };
        let target = (cur_val & !0x02 & 0x0F) | level_step | 0x01;
        let ok = wmi_write_ec(ADDR_BACKLIGHT_WHITE, target);
        if let Some(cur_trigger_byte) = wmi_read_ec(ADDR_TRIGGER_BYTE) {
            let _ = wmi_write_ec(ADDR_TRIGGER_BYTE, cur_trigger_byte | 0x20);
        }
        crate::log_info!(
            "LIGHTING",
            "Monochrome white backlight set: level_idx={} (EC=0x{:02X}) -> ok={}",
            brightness_idx,
            target,
            ok
        );
        ok
    }

    /// Apply Single-Zone EC RGB Backlight (legacy gaming chassis).
    pub fn apply_single_zone_ec(
        &self,
        enabled: bool,
        effect: u8,
        brightness_idx: u8,
        _speed_idx: u8,
        color_hex: &str,
    ) -> bool {
        self.is_sleeping.store(false, std::sync::atomic::Ordering::SeqCst);

        let hal = crate::hal::get_hardware_driver();
        if hal.kind() != crate::hal::DriverKind::TongfangAcpi {
            let is_on = enabled && brightness_idx > 0;
            let level = if is_on { brightness_idx.min(3) } else { 0 };
            let (r, g, b) = if is_on {
                parse_hex_color(color_hex)
            } else {
                (0, 0, 0)
            };
            if !is_on {
                let _ = hal.set_keyboard_effect(0, 0, 0, 0);
            } else {
                let _ = hal.set_keyboard_effect(effect, r, g, b);
            }
            let _ = hal.set_monochrome_backlight(level);
            return true;
        }

        let cur_bl_white = wmi_read_ec(ADDR_BACKLIGHT_WHITE).unwrap_or(0);
        let is_on = enabled && brightness_idx > 0;

        let mut new_bl_white = cur_bl_white;
        if is_on {
            new_bl_white &= !0x02;
            new_bl_white &= 0x0F;
            let high_nibble = match brightness_idx {
                1 => 0x30,
                2 => 0x50,
                3 => 0x70,
                _ => 0x90,
            };
            new_bl_white |= high_nibble;
        } else {
            new_bl_white = (new_bl_white & 0x0D) | 0x12;
        }
        let _ = wmi_write_ec(ADDR_BACKLIGHT_WHITE, new_bl_white);

        if let Some(cur_trigger_byte) = wmi_read_ec(ADDR_TRIGGER_BYTE) {
            let _ = wmi_write_ec(ADDR_TRIGGER_BYTE, cur_trigger_byte | 0x20);
        }

        if let Some(cur_rgb_ctrl) = wmi_read_ec(ADDR_RGB_CONTROL) {
            if (cur_rgb_ctrl & 0x07) != 0 {
                let _ = wmi_write_ec(ADDR_RGB_CONTROL, cur_rgb_ctrl & 0xF8);
            }
        }

        let cur_trigger_byte = wmi_read_ec(ADDR_TRIGGER_BYTE).unwrap_or(0);
        if !is_on {
            let _ = wmi_write_ec(ADDR_RGB_RED, 0);
            let _ = wmi_write_ec(ADDR_RGB_GREEN, 0);
            let _ = wmi_write_ec(ADDR_RGB_BLUE, 0);
            let next_trigger = (cur_trigger_byte & !0x80) | 0x20;
            let _ = wmi_write_ec(ADDR_TRIGGER_BYTE, next_trigger);
        } else if effect == 2 {
            let (r, g, b) = parse_hex_color(color_hex);
            let r_val = if r == 0 && g == 0 && b == 0 { 50 } else { ((r as u32 * 50) / 255).clamp(1, 50) as u8 };
            let g_val = if r == 0 && g == 0 && b == 0 { 40 } else { ((g as u32 * 50) / 255).clamp(1, 50) as u8 };
            let b_val = if r == 0 && g == 0 && b == 0 { 40 } else { ((b as u32 * 50) / 255).clamp(1, 50) as u8 };
            let _ = wmi_write_ec(ADDR_RGB_RED, r_val);
            let _ = wmi_write_ec(ADDR_RGB_GREEN, g_val);
            let _ = wmi_write_ec(ADDR_RGB_BLUE, b_val);
            let next_trigger = cur_trigger_byte | 0x80 | 0x20;
            let _ = wmi_write_ec(ADDR_TRIGGER_BYTE, next_trigger);
        } else {
            let (r, g, b) = parse_hex_color(color_hex);
            let (r_val, g_val, b_val) = if r == 255 && g == 255 && b == 255 {
                (50u8, 40u8, 40u8)
            } else {
                let r_l = if r == 0 { 0 } else { ((r as u32 * 50) / 255).clamp(1, 50) as u8 };
                let g_l = if g == 0 { 0 } else { ((g as u32 * 50) / 255).clamp(1, 50) as u8 };
                let b_l = if b == 0 { 0 } else { ((b as u32 * 50) / 255).clamp(1, 50) as u8 };
                (r_l, g_l, b_l)
            };
            let _ = wmi_write_ec(ADDR_RGB_RED, r_val);
            let _ = wmi_write_ec(ADDR_RGB_GREEN, g_val);
            let _ = wmi_write_ec(ADDR_RGB_BLUE, b_val);

            let next_trigger = (cur_trigger_byte & !0x80) | 0x20;
            let _ = wmi_write_ec(ADDR_TRIGGER_BYTE, next_trigger);
        }
        true
    }

    pub fn apply_lightbar(
        &self,
        _enabled: bool,
        _effect: u8,
        _brightness_idx: u8,
        _speed_idx: u8,
        _color_hex: &str,
    ) -> bool {
        false
    }

    pub fn apply_hinge(
        &self,
        _enabled: bool,
        _effect: u8,
        _brightness_idx: u8,
        _speed_idx: u8,
        _color_hex: &str,
    ) -> bool {
        false
    }

    pub fn apply_logo(&self, _enabled: bool, _effect: u8, _brightness_idx: u8, _color_hex: &str) -> bool {
        false
    }

    pub fn set_timeout(&self, _minutes: u8) -> bool {
        false
    }

    pub fn trigger_welcome(&self) -> bool {
        false
    }

    pub fn apply_hardware_override_and_reinit(
        &self,
        override_cfg: LightingHardwareOverride,
    ) -> Result<(), String> {
        let mut cfg = crate::system::config::load_config();
        cfg.lighting.hardware_override = override_cfg;
        crate::system::config::save_config(&cfg);
        Ok(())
    }

    pub fn get_runtime_status(&self) -> LightingRuntimeStatus {
        LightingRuntimeStatus {
            keyboard_engine: "none".to_string(),
            keyboard_online: false,
            keyboard_active: false,
            keyboard_fps: 0,
            lightbar_online: false,
            lightbar_active: false,
            hinge_online: false,
            hinge_active: false,
            logo_online: false,
            logo_active: false,
            is_sleeping: self.is_sleeping.load(std::sync::atomic::Ordering::Relaxed),
            hardware_override: self.state.lock().hardware_override.clone(),
            detected_baseline: LightingHardwareOverride::default(),
        }
    }
}

pub fn get_global_lighting() -> SharedIteLightingManager {
    GLOBAL_LIGHTING.get_or_init(|| Arc::new(IteLightingManager::new())).clone()
}

pub fn load_lighting_state() -> LightingPresetState {
    crate::system::config::load_config().lighting
}

pub fn save_lighting_state(state: &LightingPresetState) {
    let mut cfg = crate::system::config::load_config();
    cfg.lighting = state.clone();
    crate::system::config::save_config(&cfg);
}

fn apply_brightness(level: u8) -> u8 {
    let level = level.min(4);
    let mgr = get_global_lighting();
    let contract = crate::system::model_engine::get_active_lighting_contract();
    let ok = if contract.keyboard_type == "MonochromeWhite" || contract.keyboard_type == "SingleColor" {
        mgr.apply_monochrome_white_ec(level > 0, level)
    } else {
        mgr.apply_single_zone_ec(level > 0, 1, level, 2, "#ffffff")
    };

    let snapshot = {
        let mut st = mgr.state.lock();
        st.kb_brightness = level;
        st.kb_enabled = level > 0;
        st.clone()
    };
    save_lighting_state(&snapshot);

    if ok { level } else { 0 }
}

pub fn adjust_keyboard_brightness_step<T>(step_up: bool, _app_handle: Option<&T>) -> u8 {
    let current = get_global_lighting().state.lock().kb_brightness.min(4);
    let next = if step_up {
        (current + 1).min(4)
    } else {
        current.saturating_sub(1)
    };
    apply_brightness(next)
}

pub fn cycle_keyboard_brightness<T>(_app_handle: Option<&T>) -> u8 {
    let current = get_global_lighting().state.lock().kb_brightness.min(4);
    let next = if current >= 4 { 0 } else { current + 1 };
    apply_brightness(next)
}

pub fn set_keyboard_brightness_level<T>(level: u8, _app_handle: Option<&T>) -> u8 {
    apply_brightness(level)
}
