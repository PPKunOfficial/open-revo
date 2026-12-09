//! Linux display enumeration and refresh-rate control.
//!
//! Primary backend: niri IPC (`niri msg --json outputs`), which exposes the
//! current mode and full mode list including refresh rates. Fallback: DRM sysfs
//! (resolution only), where the refresh rate degrades to 60 Hz.

use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DisplayMonitor {
    pub device_name: String,
    pub friendly_name: String,
    pub is_primary: bool,
    pub is_internal: bool,
    pub width: u32,
    pub height: u32,
    pub current_hz: u32,
    pub supported_rates: Vec<u32>,
}

fn is_internal_connector(name: &str) -> bool {
    name.contains("eDP") || name.contains("LVDS") || name.contains("DSI")
}

fn niri_outputs() -> Option<serde_json::Value> {
    let out = Command::new("niri")
        .args(["msg", "--json", "outputs"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    serde_json::from_slice(&out.stdout).ok()
}

fn monitors_from_niri() -> Option<Vec<DisplayMonitor>> {
    let json = niri_outputs()?;
    let outputs = json.as_object()?;
    let mut monitors = Vec::new();

    for (_key, output) in outputs {
        let Some(name) = output.get("name").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(modes) = output.get("modes").and_then(|v| v.as_array()) else {
            continue;
        };
        let Some(current_idx) = output.get("current_mode").and_then(|v| v.as_u64()) else {
            continue;
        };
        let Some(current_mode) = modes.get(current_idx as usize) else {
            continue;
        };

        let width = current_mode.get("width").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let height = current_mode.get("height").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let current_hz = current_mode
            .get("refresh_rate")
            .and_then(|v| v.as_u64())
            .map(|mhz| ((mhz as f64) / 1000.0).round() as u32)
            .unwrap_or(60);

        let mut rates: Vec<u32> = modes
            .iter()
            .filter(|mode| {
                mode.get("width").and_then(|v| v.as_u64()) == Some(width as u64)
                    && mode.get("height").and_then(|v| v.as_u64()) == Some(height as u64)
            })
            .filter_map(|mode| {
                mode.get("refresh_rate")
                    .and_then(|v| v.as_u64())
                    .map(|mhz| ((mhz as f64) / 1000.0).round() as u32)
            })
            .collect();
        rates.sort_unstable();
        rates.dedup();
        if rates.is_empty() {
            rates.push(current_hz);
        }

        let make = output.get("make").and_then(|v| v.as_str()).unwrap_or("");
        let model = output.get("model").and_then(|v| v.as_str()).unwrap_or("");
        let friendly_name = match (make.is_empty(), model.is_empty()) {
            (false, false) => format!("{make} {model}"),
            (false, true) => make.to_string(),
            (true, false) => model.to_string(),
            (true, true) => name.to_string(),
        };

        let internal = is_internal_connector(name);
        monitors.push(DisplayMonitor {
            device_name: name.to_string(),
            friendly_name: if internal {
                format!("内置屏 ({friendly_name})")
            } else {
                friendly_name
            },
            is_primary: internal,
            is_internal: internal,
            width,
            height,
            current_hz,
            supported_rates: rates,
        });
    }

    if monitors.is_empty() {
        return None;
    }

    if !monitors.iter().any(|m| m.is_internal) {
        if let Some(first) = monitors.first_mut() {
            first.is_primary = true;
        }
    }

    // Present the internal panel first; the UI treats the first entry as the
    // machine's primary display.
    monitors.sort_by_key(|m| (!m.is_internal, m.device_name.clone()));

    Some(monitors)
}

fn parse_modes(raw: &str) -> Vec<(u32, u32, u32)> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let mut parts = line.split_whitespace();
        let Some(res) = parts.next() else { continue };
        let Some((w, h)) = res.split_once('x') else { continue };
        let (Ok(w), Ok(h)) = (w.parse::<u32>(), h.parse::<u32>()) else { continue };
        let hz = parts
            .next()
            .and_then(|s| s.parse::<f32>().ok())
            .map(|v| v.round() as u32)
            .unwrap_or(60);
        out.push((w, h, hz.max(1)));
    }
    out
}

fn read_drm_connector(path: &Path) -> Option<DisplayMonitor> {
    let status = std::fs::read_to_string(path.join("status")).ok()?;
    if status.trim() != "connected" {
        return None;
    }

    let name = path.file_name()?.to_string_lossy().to_string();
    let internal = is_internal_connector(&name);
    let modes = std::fs::read_to_string(path.join("modes"))
        .ok()
        .map(|raw| parse_modes(&raw))
        .unwrap_or_default();

    let (width, height, current_hz, supported_rates) = if modes.is_empty() {
        (0, 0, 60, vec![60])
    } else {
        let (w, h, hz) = modes[0];
        let mut rates: Vec<u32> = modes
            .iter()
            .filter(|(mw, mh, _)| *mw == w && *mh == h)
            .map(|(_, _, r)| *r)
            .collect();
        rates.sort_unstable();
        rates.dedup();
        (w, h, hz, rates)
    };

    Some(DisplayMonitor {
        device_name: name.clone(),
        friendly_name: if internal {
            format!("内置屏 ({name})")
        } else {
            name
        },
        is_primary: internal,
        is_internal: internal,
        width,
        height,
        current_hz,
        supported_rates,
    })
}

pub fn get_all_monitors() -> Vec<DisplayMonitor> {
    if let Some(monitors) = monitors_from_niri() {
        return monitors;
    }

    let mut monitors = Vec::new();
    let Ok(entries) = std::fs::read_dir("/sys/class/drm") else {
        return monitors;
    };

    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("card") || !name.contains('-') {
            continue;
        }
        if let Some(monitor) = read_drm_connector(&entry.path()) {
            monitors.push(monitor);
        }
    }

    if !monitors.iter().any(|m| m.is_internal) {
        if let Some(first) = monitors.first_mut() {
            first.is_primary = true;
        }
    }

    monitors.sort_by_key(|m| (!m.is_internal, m.device_name.clone()));

    monitors
}

fn find_monitor(device_name: &str) -> Option<DisplayMonitor> {
    let monitors = get_all_monitors();
    monitors
        .iter()
        .find(|m| m.device_name == device_name || m.device_name.ends_with(&format!("-{device_name}")))
        .cloned()
        .or_else(|| {
            if device_name.is_empty() {
                monitors
                    .iter()
                    .find(|m| m.is_internal)
                    .or_else(|| monitors.first())
                    .cloned()
            } else {
                None
            }
        })
}

pub fn set_monitor_refresh_rate(device_name: &str, hz: u32) -> Result<(), String> {
    let monitor = find_monitor(device_name)
        .ok_or_else(|| format!("Monitor '{device_name}' not found"))?;

    if monitor.width == 0 || monitor.height == 0 {
        return Err("Cannot switch mode: monitor resolution is unknown".to_string());
    }

    let mode = format!("{}x{}@{}", monitor.width, monitor.height, hz);
    let out = Command::new("niri")
        .args(["msg", "output", &monitor.device_name, "mode", &mode])
        .output()
        .map_err(|e| format!("failed to run niri: {e}"))?;

    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "niri mode switch failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

fn primary_monitor() -> Option<DisplayMonitor> {
    let monitors = get_all_monitors();
    monitors
        .iter()
        .find(|m| m.is_internal)
        .or_else(|| monitors.first())
        .cloned()
}

pub fn get_refresh_rate() -> u32 {
    primary_monitor().map(|m| m.current_hz).unwrap_or(60)
}

pub fn get_available_refresh_rates() -> Vec<u32> {
    let rates = primary_monitor()
        .map(|m| m.supported_rates)
        .unwrap_or_default();
    if rates.is_empty() {
        vec![60]
    } else {
        rates
    }
}

pub fn set_refresh_rate(hz: u32) -> Result<(), String> {
    let monitor = primary_monitor().ok_or_else(|| "No monitor found".to_string())?;
    set_monitor_refresh_rate(&monitor.device_name, hz)
}

fn backlight_path() -> Option<std::path::PathBuf> {
    let entries = std::fs::read_dir("/sys/class/backlight").ok()?;
    for entry in entries.flatten() {
        if entry.path().join("brightness").exists() {
            return Some(entry.path());
        }
    }
    None
}

pub fn get_brightness() -> Result<u8, String> {
    let dir = backlight_path().ok_or_else(|| "No backlight device found".to_string())?;
    let cur = std::fs::read_to_string(dir.join("brightness"))
        .map_err(|e| e.to_string())?
        .trim()
        .parse::<u32>()
        .map_err(|e| e.to_string())?;
    let max = std::fs::read_to_string(dir.join("max_brightness"))
        .map_err(|e| e.to_string())?
        .trim()
        .parse::<u32>()
        .map_err(|e| e.to_string())?;
    if max == 0 {
        return Ok(0);
    }
    Ok(((cur * 100 + max / 2) / max).min(100) as u8)
}

pub fn set_brightness(level: u8) -> Result<(), String> {
    let dir = backlight_path().ok_or_else(|| "No backlight device found".to_string())?;
    let max = std::fs::read_to_string(dir.join("max_brightness"))
        .map_err(|e| e.to_string())?
        .trim()
        .parse::<u32>()
        .map_err(|e| e.to_string())?;
    let target = (max as u64 * level.min(100) as u64 / 100) as u32;
    std::fs::write(dir.join("brightness"), target.to_string())
        .map_err(|e| format!("write backlight: {e}"))
}
