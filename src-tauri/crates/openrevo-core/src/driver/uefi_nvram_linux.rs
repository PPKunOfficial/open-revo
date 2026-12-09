//! Linux UEFI/NVRAM stubs.
//!
//! Reading and writing vendor UEFI variables requires Windows firmware APIs.
//! Linux exposes them through efivarfs, but the vendor GUID/format mapping is
//! not implemented yet, so callers fall back to safe defaults.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BiosMenuStatus {
    pub supported: bool,
    pub enabled: bool,
    pub ap_version: u8,
    pub is_50_series: bool,
    #[serde(default)]
    pub is_amd: bool,
    pub hardware_read: bool,
    pub error: Option<String>,
    #[serde(default)]
    pub cpu_oc_supported: bool,
    #[serde(default)]
    pub cpu_oc_enabled: bool,
    #[serde(default)]
    pub mem_oc_supported: bool,
    #[serde(default)]
    pub mem_oc_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GpuModeHardwareStatus {
    pub current_mode: String,
    pub raw_value: u8,
    pub platform: String,
    pub cpu_name: String,
    pub hardware_read: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GpuCapabilities {
    pub supports_dgpu: bool,
    pub supports_hybrid: bool,
    pub supports_igpu_only: bool,
    pub reason_igpu_unsupported: Option<String>,
    pub platform: String,
    pub is_50_series: bool,
    pub is_30_series: bool,
    pub baseboard: String,
    pub gpu_name: String,
    #[serde(default)]
    pub is_safety_locked: bool,
    #[serde(default)]
    pub user_unlocked: bool,
    #[serde(default)]
    pub supports_hotswitch: bool,
    #[serde(default)]
    pub acpi_igpu_active: bool,
}

#[derive(Debug, Clone, Default)]
pub struct NvramBuffer {
    pub buf: Vec<u8>,
    pub bytes_read: u32,
    pub var_name: &'static str,
    pub ap_version: u8,
    pub is_50_series: bool,
}

fn read_dmi(name: &str) -> String {
    std::fs::read_to_string(format!("/sys/class/dmi/id/{name}"))
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

fn has_nvidia_dgpu() -> bool {
    let entries = match std::fs::read_dir("/sys/bus/pci/devices") {
        Ok(e) => e,
        Err(_) => return false,
    };
    for entry in entries.flatten() {
        let vendor = std::fs::read_to_string(entry.path().join("vendor")).unwrap_or_default();
        if vendor.trim().eq_ignore_ascii_case("0x10de") {
            return true;
        }
    }
    false
}

pub fn get_cpu_info() -> (String, bool) {
    let cpuinfo = std::fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    let name = cpuinfo
        .lines()
        .find(|l| l.to_ascii_lowercase().starts_with("model name"))
        .and_then(|l| l.split(':').nth(1))
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "Unknown CPU".to_string());
    let is_amd = cpuinfo.to_ascii_lowercase().contains("amd");
    (name, is_amd)
}

pub fn is_reboot_in_progress() -> bool {
    false
}

pub fn read_active_nvram() -> Result<NvramBuffer, String> {
    Err("UEFI vendor variables are not supported on Linux yet".to_string())
}

pub fn unlock_magic_door() {}

pub fn write_active_nvram(_var_name: &str, _is_50_series: bool, _buf: &[u8]) -> Result<(), String> {
    Err("UEFI vendor variables are not supported on Linux yet".to_string())
}

pub fn probe_gpu_capabilities() -> GpuCapabilities {
    let (_, is_amd) = get_cpu_info();
    let has_dgpu = has_nvidia_dgpu();
    GpuCapabilities {
        supports_dgpu: has_dgpu,
        supports_hybrid: has_dgpu,
        supports_igpu_only: false,
        reason_igpu_unsupported: Some(
            "Linux 端口暂不支持纯核显 MUX 模式切换，已启用安全锁。".to_string(),
        ),
        platform: if is_amd { "amd" } else { "intel" }.to_string(),
        is_50_series: false,
        is_30_series: false,
        baseboard: read_dmi("board_name"),
        gpu_name: if has_dgpu { "NVIDIA Discrete GPU".to_string() } else { String::new() },
        is_safety_locked: true,
        user_unlocked: false,
        supports_hotswitch: false,
        acpi_igpu_active: false,
    }
}

pub fn read_bios_advanced_menu_status() -> BiosMenuStatus {
    BiosMenuStatus {
        error: Some("UEFI advanced menu status is not implemented on Linux".to_string()),
        ..Default::default()
    }
}

pub fn read_gpu_mode() -> GpuModeHardwareStatus {
    GpuModeHardwareStatus {
        current_mode: "hybrid".to_string(),
        raw_value: 0,
        platform: if get_cpu_info().1 { "amd" } else { "intel" }.to_string(),
        cpu_name: get_cpu_info().0,
        hardware_read: false,
        error: Some("GPU MUX switching is not implemented on Linux yet".to_string()),
    }
}

pub fn write_gpu_mode(_target_mode: &str) -> Result<GpuModeHardwareStatus, String> {
    Err("GPU MUX switching is not implemented on Linux yet (safety locked)".to_string())
}

pub fn trigger_graceful_reboot(_stabilize_delay_ms: u64) -> Result<(), String> {
    Err("Graceful OEM reboot is not implemented on Linux; use systemctl reboot".to_string())
}

pub fn write_bios_advanced_menu_status(_enable: bool) -> Result<BiosMenuStatus, String> {
    Err("UEFI advanced menu writes are not supported on Linux".to_string())
}
