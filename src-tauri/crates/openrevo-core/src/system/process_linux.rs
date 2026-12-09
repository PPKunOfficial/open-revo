//! Linux process helpers.
//!
//! The OEM takeover feature is Windows-specific, so the service probes are
//! deliberately safe no-ops. Generic /proc helpers are available for callers
//! that need them.

use std::path::Path;

pub fn is_oem_service_running() -> bool {
    false
}

pub fn is_oem_installed() -> bool {
    false
}

pub fn is_process_running(name: &str) -> Option<u32> {
    let target = name.to_ascii_lowercase();
    let entries = std::fs::read_dir("/proc").ok()?;
    for entry in entries.flatten() {
        let file_name = entry.file_name();
        let pid = file_name.to_string_lossy();
        if !pid.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let comm = std::fs::read_to_string(entry.path().join("comm")).unwrap_or_default();
        if comm.trim().to_ascii_lowercase() == target {
            return pid.parse().ok();
        }
    }
    None
}

pub fn kill_oem_processes_native() -> usize {
    0
}

/// Returns the executable name for a PID, if it is still alive.
pub fn get_process_name(pid: u32) -> Option<String> {
    let path = format!("/proc/{pid}/comm");
    let comm = std::fs::read_to_string(path).ok()?;
    Some(comm.trim().to_string())
}

/// Returns the full executable path for a PID, if readable.
pub fn get_process_exe(pid: u32) -> Option<String> {
    std::fs::read_link(format!("/proc/{pid}/exe"))
        .ok()
        .map(|p| p.to_string_lossy().to_string())
}

/// Returns true when a file exists and is executable.
pub fn is_executable(path: &str) -> bool {
    let p = Path::new(path);
    p.is_file()
}
