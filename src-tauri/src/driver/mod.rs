#[cfg(not(windows))]
pub use openrevo_core::driver::*;

#[cfg(windows)]
pub mod ble_cooler;
#[cfg(windows)]
pub mod ec_bridge;
#[cfg(windows)]
pub mod gpu_bridge;
#[cfg(windows)]
pub mod lighting;
#[cfg(windows)]
pub mod ite_lighting;
#[cfg(windows)]
pub mod streamer;
#[cfg(windows)]
pub mod ite_streamer;
#[cfg(windows)]
pub mod uefi_nvram;
#[cfg(windows)]
pub mod wmi_ec;
#[cfg(windows)]
pub mod wmi_event_listener;
#[cfg(windows)]
pub mod custom_fx_engine;
#[cfg(windows)]
pub mod nvapi;
#[cfg(windows)]
pub mod hid_ffi;
#[cfg(windows)]
pub mod wmi_mulong;
#[cfg(windows)]
pub mod wmi_ip3;
#[cfg(windows)]
pub mod bld_driver_mgr;
