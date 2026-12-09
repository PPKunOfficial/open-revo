//! Linux OEM takeover stubs.
//!
//! Mechrevo's official control center is a Windows application, so there is
//! nothing to take over on Linux.

use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum ControlCenterLocation {
    Win32Exe(PathBuf),
    UwpApp(String),
}

pub const OEM_SERVICES: &[&str] = &[];

pub fn is_oem_installed() -> bool {
    false
}

pub fn is_oem_running() -> bool {
    false
}

pub fn find_official_control_center() -> Option<ControlCenterLocation> {
    None
}
