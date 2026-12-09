pub mod actuator;
pub mod boot_trace;
pub mod config;
pub mod cpu_monitor;
pub mod hardware_probe;
pub mod logger;
pub mod model_engine;
pub mod power;
pub mod power_mode;
pub mod raw_gateway;
pub mod telemetry;

#[cfg(windows)]
pub mod color_calibration;
#[cfg(not(windows))]
#[path = "color_calibration_linux.rs"]
pub mod color_calibration;

#[cfg(windows)]
pub mod autostart;
#[cfg(not(windows))]
#[path = "autostart_linux.rs"]
pub mod autostart;

#[cfg(windows)]
pub mod display;
#[cfg(not(windows))]
#[path = "display_linux.rs"]
pub mod display;

#[cfg(windows)]
pub mod process;
#[cfg(not(windows))]
#[path = "process_linux.rs"]
pub mod process;

#[cfg(windows)]
pub mod service_mgr;
#[cfg(not(windows))]
#[path = "service_mgr_linux.rs"]
pub mod service_mgr;

#[cfg(windows)]
pub mod switches;
#[cfg(not(windows))]
#[path = "switches_linux.rs"]
pub mod switches;

#[cfg(windows)]
pub mod device_switches;
#[cfg(not(windows))]
#[path = "device_switches_linux.rs"]
pub mod device_switches;

#[cfg(windows)]
pub mod takeover;
#[cfg(not(windows))]
#[path = "takeover_linux.rs"]
pub mod takeover;
