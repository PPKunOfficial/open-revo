//! Linux power status via sysfs.

use std::sync::OnceLock;

fn read_sysfs(path: &str) -> Option<String> {
    std::fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

fn battery_dir() -> Option<String> {
    let entries = std::fs::read_dir("/sys/class/power_supply").ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        let kind = std::fs::read_to_string(path.join("type")).unwrap_or_default();
        if kind.trim() == "Battery" {
            return Some(path.to_string_lossy().to_string());
        }
    }
    None
}

fn ac_online() -> Option<bool> {
    let entries = std::fs::read_dir("/sys/class/power_supply").ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        let kind = std::fs::read_to_string(path.join("type")).unwrap_or_default();
        if kind.trim() == "Mains" {
            return read_sysfs(&path.join("online").to_string_lossy())
                .map(|v| v == "1");
        }
    }
    None
}

pub fn get_live_power_status() -> (u8, bool, bool) {
    let percent = battery_dir()
        .and_then(|dir| read_sysfs(&format!("{dir}/capacity")))
        .and_then(|v| v.parse::<u8>().ok())
        .map(|v| v.min(100))
        .unwrap_or(100);

    let is_ac = ac_online().unwrap_or(true);

    let is_charging = battery_dir()
        .and_then(|dir| read_sysfs(&format!("{dir}/status")))
        .map(|s| s.eq_ignore_ascii_case("Charging"))
        .unwrap_or(false);

    (percent, is_ac, is_charging)
}

static DGPU_CACHE: OnceLock<bool> = OnceLock::new();

pub fn is_discrete_gpu_name(name: &str) -> bool {
    let upper = name.to_uppercase();
    upper.contains("NVIDIA")
        || upper.contains("GEFORCE")
        || upper.contains("RTX")
        || upper.contains("QUADRO")
        || upper.contains("RADEON RX")
        || upper.contains("ARC A")
}

pub fn check_dgpu_present() -> bool {
    *DGPU_CACHE.get_or_init(|| {
        if let Some(manifest) = crate::hal::declarative::load_matched_manifest() {
            if !manifest.capabilities.discrete_gpu {
                return false;
            }
        }

        // PCI vendor scan: 0x10de = NVIDIA, 0x1002 = AMD (only RX-class dGPUs).
        if let Ok(entries) = std::fs::read_dir("/sys/bus/pci/devices") {
            for entry in entries.flatten() {
                let vendor = std::fs::read_to_string(entry.path().join("vendor")).unwrap_or_default();
                let class = std::fs::read_to_string(entry.path().join("class")).unwrap_or_default();
                let vendor = vendor.trim().to_ascii_lowercase();
                let class = class.trim().to_ascii_lowercase();
                if vendor == "0x10de" && class.starts_with("0x03") {
                    return true;
                }
            }
        }

        false
    })
}

pub fn is_thin_and_light_or_pure_igpu() -> bool {
    if crate::hal::platform_probe::is_ultrabook() {
        return true;
    }

    let hal = crate::hal::get_hardware_driver();
    if hal.kind() != crate::hal::DriverKind::TongfangAcpi {
        return true;
    }

    !check_dgpu_present()
}

pub fn decide_power_online_status(is_thin_and_light: bool, ec_pwr: Option<u8>, is_ac: bool) -> bool {
    if let Some(pwr) = ec_pwr {
        if (pwr & crate::driver::wmi_ec::POWER_STATUS_DC_JACK) != 0 {
            return true;
        }

        if (pwr & crate::driver::wmi_ec::POWER_STATUS_TYPE_C_MASK) != 0 {
            if is_thin_and_light {
                return true;
            } else {
                crate::log_info!(
                    "POWER",
                    "Gating high power modes: Type-C PD active (PowerStatus=0x{:02X})",
                    pwr
                );
                return false;
            }
        }
    }

    is_ac
}

pub fn is_dc_round_plugged_in() -> bool {
    let is_thin_and_light = is_thin_and_light_or_pure_igpu();
    let ec_pwr = if crate::hal::platform_probe::is_tongfang_family() {
        crate::driver::wmi_ec::wmi_read_ec(crate::driver::wmi_ec::ADDR_POWER_STATUS)
    } else {
        None
    };
    let (_, is_ac, _) = get_live_power_status();
    decide_power_online_status(is_thin_and_light, ec_pwr, is_ac)
}
