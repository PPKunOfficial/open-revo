//! Linux stub for the Shenzhen IP3 WMI channel (Wujie 14 IP3).
//!
//! IP3 boards are not the target of the first Linux milestone. The generic
//! `\_SB.INOU.ECRR/ECRW` transport remains available for Uniwill boards.

pub const IP3_BL_GROUP: u8 = 3;
pub const IP3_BL_OFFSET: u8 = 0xE2;

pub fn probe_ip3_available() -> bool {
    false
}

pub fn is_ip3_available() -> bool {
    false
}

pub fn ip3_get_power_mode() -> Option<u8> {
    None
}

pub fn ip3_set_power_mode(_raw_mode: u8) -> bool {
    false
}

pub fn ip3_read_ec_reg(_group: u8, _offset: u8) -> Option<u8> {
    None
}

pub fn ip3_write_ec_reg(_group: u8, _offset: u8, _value: u8) -> bool {
    false
}

pub fn ip3_set_keyboard_backlight_level(_level_idx: u8) -> bool {
    false
}

pub fn ip3_get_keyboard_backlight_level() -> Option<u8> {
    None
}
