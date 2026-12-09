pub mod ec_bridge;
pub mod ec_ipc;
#[cfg(windows)]
pub mod custom_fx_engine;
#[cfg(not(windows))]
#[path = "custom_fx_engine_linux.rs"]
pub mod custom_fx_engine;
pub mod gpu_bridge;
pub mod wmi_ec;
pub mod nvapi;

#[cfg(windows)]
pub mod ble_cooler;
#[cfg(not(windows))]
#[path = "ble_cooler_linux.rs"]
pub mod ble_cooler;

#[cfg(windows)]
pub mod lighting;
#[cfg(not(windows))]
#[path = "lighting_linux.rs"]
pub mod lighting;

#[cfg(windows)]
pub mod ite_lighting;
#[cfg(not(windows))]
#[path = "ite_lighting_linux.rs"]
pub mod ite_lighting;

#[cfg(windows)]
pub mod streamer;
#[cfg(not(windows))]
#[path = "streamer_linux.rs"]
pub mod streamer;

#[cfg(windows)]
pub mod ite_streamer;
#[cfg(not(windows))]
#[path = "ite_streamer_linux.rs"]
pub mod ite_streamer;

#[cfg(windows)]
pub mod uefi_nvram;
#[cfg(not(windows))]
#[path = "uefi_nvram_linux.rs"]
pub mod uefi_nvram;

#[cfg(windows)]
pub mod wmi_event_listener;

#[cfg(windows)]
pub mod hid_ffi;

#[cfg(windows)]
pub mod wmi_mulong;
#[cfg(not(windows))]
#[path = "wmi_mulong_linux.rs"]
pub mod wmi_mulong;

#[cfg(windows)]
pub mod wmi_ip3;
#[cfg(not(windows))]
#[path = "wmi_ip3_linux.rs"]
pub mod wmi_ip3;

#[cfg(windows)]
pub mod bld_driver_mgr;
#[cfg(not(windows))]
#[path = "bld_driver_mgr_linux.rs"]
pub mod bld_driver_mgr;
