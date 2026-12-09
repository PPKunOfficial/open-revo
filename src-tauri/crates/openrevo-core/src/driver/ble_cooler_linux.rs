//! Linux BLE water-cooler stubs (phase 1).
//!
//! The Windows backend uses WinRT Bluetooth APIs. On Linux this will be
//! implemented with BlueZ/btleplug; until then every control is a no-op and
//! the state machine stays disconnected.

use parking_lot::RwLock;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8};
use std::sync::{Arc, OnceLock};

pub const DEFAULT_WATER_COOLER_MAC: u64 = 0;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct WaterCoolerDevice {
    pub mac_address: String,
    pub mac_u64: u64,
    pub name: String,
    pub rssi: Option<i16>,
    pub is_paired: bool,
    pub is_current: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CoolerPumpTier {
    Stop = 0,
    Silent = 1,
    Standard = 2,
    Turbo = 3,
}

impl CoolerPumpTier {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Stop,
            1 => Self::Silent,
            3 => Self::Turbo,
            _ => Self::Standard,
        }
    }

    pub fn to_hardware_params(self) -> (u8, u8, u8) {
        match self {
            Self::Stop => (0x00, 0, 0),
            Self::Silent => (0x01, 7, 45),
            Self::Standard => (0x01, 7, 45),
            Self::Turbo => (0x01, 2, 0),
        }
    }
}

pub struct WaterCoolerState {
    pub connected: AtomicBool,
    pub is_flow_ok: AtomicBool,
    pub meter_state: AtomicU8,
    pub pump_voltage: AtomicU8,
    pub pump_tier: AtomicU8,
    pub fan_duty: AtomicU8,
    pub pump_rpm: AtomicU32,
    pub running: AtomicBool,
    pub strategy: Arc<RwLock<String>>,
    pub curve_points: Arc<RwLock<Vec<crate::system::config::CoolerCurvePoint>>>,
    pub last_applied_temp: AtomicU8,
    pub pump_start_temp: AtomicU8,
    pub pump_turbo_temp: AtomicU8,
    pub safety_tripped: AtomicBool,
    pub is_priming: AtomicBool,
    pub led_on: AtomicBool,
    pub led_r: AtomicU8,
    pub led_g: AtomicU8,
    pub led_b: AtomicU8,
    pub led_mode: AtomicU8,
    pub led_dirty: AtomicBool,
    pub params_dirty: AtomicBool,
    pub is_suspended: AtomicBool,
}

impl WaterCoolerState {
    fn new() -> Self {
        Self {
            connected: AtomicBool::new(false),
            is_flow_ok: AtomicBool::new(false),
            meter_state: AtomicU8::new(0),
            pump_voltage: AtomicU8::new(0),
            pump_tier: AtomicU8::new(0),
            fan_duty: AtomicU8::new(0),
            pump_rpm: AtomicU32::new(0),
            running: AtomicBool::new(false),
            strategy: Arc::new(RwLock::new("auto".to_string())),
            curve_points: Arc::new(RwLock::new(Vec::new())),
            last_applied_temp: AtomicU8::new(0),
            pump_start_temp: AtomicU8::new(55),
            pump_turbo_temp: AtomicU8::new(90),
            safety_tripped: AtomicBool::new(false),
            is_priming: AtomicBool::new(false),
            led_on: AtomicBool::new(false),
            led_r: AtomicU8::new(0),
            led_g: AtomicU8::new(0),
            led_b: AtomicU8::new(0),
            led_mode: AtomicU8::new(2),
            led_dirty: AtomicBool::new(false),
            params_dirty: AtomicBool::new(false),
            is_suspended: AtomicBool::new(false),
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CoolerTelemetry {
    pub connected: bool,
    pub is_flow_ok: bool,
    pub meter_state: u8,
    pub pump_voltage: u8,
    pub pump_tier: u8,
    pub fan_duty: u8,
    pub pump_rpm: u32,
    pub running: bool,
    pub safety_tripped: bool,
    pub is_priming: bool,
    pub led_on: bool,
    pub led_r: u8,
    pub led_g: u8,
    pub led_b: u8,
    pub led_mode: u8,
    pub mac_address: String,
    pub strategy: String,
    pub curve_points: Vec<crate::system::config::CoolerCurvePoint>,
    pub pump_start_temp: u8,
    pub pump_turbo_temp: u8,
}

impl Default for CoolerTelemetry {
    fn default() -> Self {
        Self {
            connected: false,
            is_flow_ok: false,
            meter_state: 0,
            pump_voltage: 0,
            pump_tier: 0,
            fan_duty: 0,
            pump_rpm: 0,
            running: false,
            safety_tripped: false,
            is_priming: false,
            led_on: false,
            led_r: 0,
            led_g: 0,
            led_b: 0,
            led_mode: 2,
            mac_address: String::new(),
            strategy: "auto".to_string(),
            curve_points: Vec::new(),
            pump_start_temp: 55,
            pump_turbo_temp: 90,
        }
    }
}

pub struct BleCoolerController {
    state: Arc<WaterCoolerState>,
}

impl BleCoolerController {
    pub fn new() -> Self {
        Self { state: Arc::new(WaterCoolerState::new()) }
    }

    pub fn state(&self) -> Arc<WaterCoolerState> {
        Arc::clone(&self.state)
    }

    pub fn get_telemetry(&self) -> CoolerTelemetry {
        CoolerTelemetry {
            connected: self.state.connected.load(std::sync::atomic::Ordering::SeqCst),
            is_flow_ok: self.state.is_flow_ok.load(std::sync::atomic::Ordering::SeqCst),
            meter_state: self.state.meter_state.load(std::sync::atomic::Ordering::SeqCst),
            pump_voltage: self.state.pump_voltage.load(std::sync::atomic::Ordering::SeqCst),
            pump_tier: self.state.pump_tier.load(std::sync::atomic::Ordering::SeqCst),
            fan_duty: self.state.fan_duty.load(std::sync::atomic::Ordering::SeqCst),
            pump_rpm: self.state.pump_rpm.load(std::sync::atomic::Ordering::SeqCst),
            running: self.state.running.load(std::sync::atomic::Ordering::SeqCst),
            safety_tripped: self.state.safety_tripped.load(std::sync::atomic::Ordering::SeqCst),
            is_priming: self.state.is_priming.load(std::sync::atomic::Ordering::SeqCst),
            led_on: self.state.led_on.load(std::sync::atomic::Ordering::SeqCst),
            led_r: self.state.led_r.load(std::sync::atomic::Ordering::SeqCst),
            led_g: self.state.led_g.load(std::sync::atomic::Ordering::SeqCst),
            led_b: self.state.led_b.load(std::sync::atomic::Ordering::SeqCst),
            led_mode: self.state.led_mode.load(std::sync::atomic::Ordering::SeqCst),
            mac_address: String::new(),
            strategy: self.state.strategy.read().clone(),
            curve_points: self.state.curve_points.read().clone(),
            pump_start_temp: self.state.pump_start_temp.load(std::sync::atomic::Ordering::SeqCst),
            pump_turbo_temp: self.state.pump_turbo_temp.load(std::sync::atomic::Ordering::SeqCst),
        }
    }

    pub fn get_mac(&self) -> u64 {
        DEFAULT_WATER_COOLER_MAC
    }

    pub fn set_mac(&self, _mac: u64) {}

    pub fn resume_after_wake(&self) {}

    pub fn start_active_cooling(&self) {}

    pub fn stop_and_shutdown(&self) {}

    pub fn reconnect(&self) {}

    pub fn reset_defaults(&self) {
        self.state.pump_start_temp.store(55, std::sync::atomic::Ordering::SeqCst);
        self.state.pump_turbo_temp.store(90, std::sync::atomic::Ordering::SeqCst);
    }

    pub fn set_led(&self, _on: bool, _r: u8, _g: u8, _b: u8, _mode: u8) {}

    pub fn set_params(&self, _pump_v: Option<u8>, _fan_d: Option<u8>) {}

    pub fn set_pump_thresholds(&self, start_temp: u8, turbo_temp: u8) -> CoolerTelemetry {
        self.state.pump_start_temp.store(start_temp, std::sync::atomic::Ordering::SeqCst);
        self.state.pump_turbo_temp.store(turbo_temp, std::sync::atomic::Ordering::SeqCst);
        self.get_telemetry()
    }

    pub fn set_strategy(&self, strategy: &str, curve: Option<Vec<crate::system::config::CoolerCurvePoint>>) {
        *self.state.strategy.write() = strategy.to_string();
        if let Some(points) = curve {
            *self.state.curve_points.write() = points;
        }
    }

    pub fn trigger_fill_water(&self) {}
}

static GLOBAL_COOLER: OnceLock<Arc<BleCoolerController>> = OnceLock::new();

pub fn get_global_cooler() -> Arc<BleCoolerController> {
    GLOBAL_COOLER.get_or_init(|| Arc::new(BleCoolerController::new())).clone()
}

pub fn mac_str_to_u64(mac_str: &str) -> Option<u64> {
    let clean: String = mac_str.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    u64::from_str_radix(&clean, 16).ok()
}

pub fn mac_u64_to_str(mac: u64) -> String {
    format!("{:012X}", mac)
}

pub fn find_all_paired_water_coolers() -> Vec<(u64, String)> {
    Vec::new()
}

pub fn find_paired_water_cooler_mac() -> Option<u64> {
    None
}

pub fn scan_for_water_cooler(_timeout: std::time::Duration) -> Result<u64, String> {
    Err("BLE water cooler scanning is not implemented on Linux yet".to_string())
}

pub fn scan_all_water_coolers(_timeout: std::time::Duration) -> Result<Vec<WaterCoolerDevice>, String> {
    Err("BLE water cooler scanning is not implemented on Linux yet".to_string())
}
