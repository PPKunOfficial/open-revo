//! Development probe for the Linux port.
//! Requires the openrevo-ec-daemon to be running.

fn main() {
    use openrevo_core::driver::wmi_ec;
    use openrevo_core::system::{hardware_probe, model_engine};

    println!("== OpenRevo Linux core probe ==");
    println!("ec daemon reachable: {}", openrevo_core::driver::ec_ipc::ping());
    println!("device full name: {}", model_engine::get_device_full_name());
    println!(
        "project id: {:?}",
        wmi_ec::wmi_read_ec(wmi_ec::ADDR_PROJECT_ID)
    );
    println!(
        "support bytes: {:?}",
        wmi_ec::wmi_batch_read_ec(&[
            wmi_ec::ADDR_SUPPORT_BYTE1,
            wmi_ec::ADDR_SUPPORT_BYTE2,
            wmi_ec::ADDR_TRIGGER_BYTE,
            wmi_ec::ADDR_STATUS_BYTE,
        ])
    );
    println!(
        "fan rpm bytes: {:?}",
        wmi_ec::wmi_batch_read_ec(&[
            wmi_ec::ADDR_MAIN_FAN_RPM_B1,
            wmi_ec::ADDR_MAIN_FAN_RPM_B2,
            wmi_ec::ADDR_SECOND_FAN_RPM_B1,
            wmi_ec::ADDR_SECOND_FAN_RPM_B2,
        ])
    );
    println!(
        "power status: {:?}",
        wmi_ec::wmi_read_ec(wmi_ec::ADDR_POWER_STATUS)
    );
    println!(
        "live power status: {:?}",
        openrevo_core::system::power::status::get_live_power_status()
    );
    println!(
        "dc round plugged: {}",
        openrevo_core::system::power::status::is_dc_round_plugged_in()
    );
    println!(
        "hardware support flags: {:?}",
        wmi_ec::get_hardware_support_flags()
    );

    let mut profiles = model_engine::get_builtin_profiles();
    let changed = model_engine::sync_active_machine_profile(&mut profiles);
    println!("profile sync changed: {changed}");
    for p in profiles.iter().take(3) {
        println!(
            "profile: id={} display={} mine={} project_id={} kb={}",
            p.model_id, p.display_name, p.mine, p.project_id, p.keyboard_type
        );
    }

    let snapshot = hardware_probe::get_hardware_snapshot_cached();
    match serde_json::to_string_pretty(snapshot) {
        Ok(json) => println!("hardware snapshot:\n{json}"),
        Err(e) => println!("snapshot serialize error: {e}"),
    }

    let gpu = openrevo_core::driver::gpu_bridge::get_global_gpu();
    std::thread::sleep(std::time::Duration::from_millis(2500));
    let gpu = gpu.lock();
    println!(
        "gpu: name={} temp={} usage={} vram={} power_limits={:?}",
        gpu.get_name(0),
        gpu.get_temp(0),
        gpu.get_usage(0),
        gpu.get_vram_mb(0),
        gpu.get_power_limits()
    );
}
