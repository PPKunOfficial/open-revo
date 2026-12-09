//! Linux stub for the Baolongda (BLD) kernel driver.
//!
//! The Windows backend loads `Bldring64.sys`. The first Linux milestone
//! targets Uniwill/INOU boards, so BLD-specific fan/RGB entry points are no-ops.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BldFanControlMode {
    Auto,
    Manual,
}

pub fn start_bld_fan_heartbeat() {}

pub fn set_bld_fan_manual_clamp(_cpu_rpm: u16, _gpu_rpm: u16) {}

pub fn set_bld_fan_curve(
    _cpu_curve: Vec<crate::system::config::FanCurvePoint>,
    _gpu_curve: Vec<crate::system::config::FanCurvePoint>,
    _ramp_enabled: bool,
    _ramp_speed_ms: u16,
) {}

pub fn restore_bld_fan_auto() {}

pub fn is_bld_fan_clamped() -> bool {
    false
}

pub fn get_bld_fan_clamp_rpm() -> u16 {
    0
}

pub fn set_bld_fan_clamp_rpm(_rpm: u16) {}

pub fn start_bld_rainbow(_anchor_rgb: Option<(u8, u8, u8)>) {}

pub fn stop_bld_rainbow() {}

pub fn is_bld_rainbow_active() -> bool {
    false
}

pub fn shutdown_bld_driver_on_exit() {}
