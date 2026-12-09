//! Linux OEM service stubs.
//!
//! There is no Windows service / kernel driver to install on Linux. The EC
//! daemon (openrevo-ec-daemon) is managed separately by systemd.

pub fn pause_oem_services() -> Result<(), String> {
    Ok(())
}

pub fn restore_oem_services() -> Result<(), String> {
    Ok(())
}

pub fn resume_oem_services() -> Result<(), String> {
    Ok(())
}

pub fn ensure_acpi_driver_ready() -> Result<(), String> {
    Ok(())
}
