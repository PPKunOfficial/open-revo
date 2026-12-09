//! Linux autostart stubs.
//!
//! The desktop-integration phase will write an XDG autostart .desktop file.
//! For now startup alignment is a no-op.

pub fn sync_autostart_target_path() {}

pub fn is_autostart_enabled() -> bool {
    false
}

pub fn set_autostart_enabled(_enabled: bool) -> Result<bool, String> {
    Err("XDG autostart is not implemented yet".to_string())
}
