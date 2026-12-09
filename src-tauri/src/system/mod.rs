#[cfg(windows)]
pub mod autostart;
#[cfg(windows)]
pub mod config;
#[cfg(windows)]
pub mod display;
#[cfg(windows)]
pub mod hooks;
#[cfg(windows)]
pub mod process;
#[cfg(windows)]
pub mod service_mgr;
#[cfg(windows)]
pub mod device_switches;
#[cfg(windows)]
pub mod switches;
#[cfg(windows)]
pub mod cpu_monitor;
#[cfg(windows)]
pub mod power_listener;
#[cfg(windows)]
pub mod power_mode;
#[cfg(windows)]
pub mod power;
#[cfg(windows)]
pub mod logger;
#[cfg(windows)]
pub mod hardware_probe;
#[cfg(windows)]
pub mod model_engine;
#[cfg(windows)]
pub mod osd_window;
#[cfg(windows)]
pub mod display_tuning;
#[cfg(windows)]
pub mod color_calibration;
#[cfg(windows)]
pub mod boot_trace;
#[cfg(windows)]
pub mod actuator;
#[cfg(windows)]
pub mod tray;
#[cfg(windows)]
pub mod window;
#[cfg(windows)]
pub mod telemetry;
#[cfg(windows)]
pub mod widget_manager;
#[cfg(windows)]
pub mod webview_orchestrator;
#[cfg(windows)]
pub mod takeover;
#[cfg(windows)]
pub mod plugin_service;
#[cfg(windows)]
pub mod shortcuts;
#[cfg(windows)]
pub mod raw_gateway;
#[cfg(windows)]
pub mod watcher_hub;

// Linux: reuse the portable openrevo-core implementations.
#[cfg(not(windows))]
pub use openrevo_core::system::{
    actuator, autostart, config, cpu_monitor, device_switches, display, hardware_probe, logger,
    model_engine, power, power_mode, process, raw_gateway, service_mgr, switches, takeover,
};
#[cfg(not(windows))]
pub use openrevo_core::system::color_calibration;

// Linux: app-local modules that own Tauri commands and shell integration.
#[cfg(not(windows))]
pub mod boot_trace;
#[cfg(not(windows))]
pub mod telemetry;

// Linux: application-shell modules kept in the Tauri layer.
#[cfg(not(windows))]
#[path = "hooks_linux.rs"]
pub mod hooks;
#[cfg(not(windows))]
pub mod osd_window;
#[cfg(not(windows))]
pub mod display_tuning;
#[cfg(not(windows))]
pub mod tray;
#[cfg(not(windows))]
pub mod window;
#[cfg(not(windows))]
pub mod widget_manager;
#[cfg(not(windows))]
pub mod webview_orchestrator;
#[cfg(not(windows))]
pub mod plugin_service;
#[cfg(not(windows))]
pub mod shortcuts;
#[cfg(not(windows))]
pub mod watcher_hub;
