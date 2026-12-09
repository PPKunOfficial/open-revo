//! Linux keyboard/global-hook stubs (phase 1).
//!
//! The Windows backend installs a WH_KEYBOARD_LL hook. Linux will need evdev
//! or the Tauri global-shortcut plugin; until then the hooks are no-ops.

use tauri::AppHandle;

pub fn init_hooks(_app: &AppHandle) {}

pub fn is_win_key_locked() -> bool {
    false
}

pub fn set_win_key_locked(_locked: bool) {}
