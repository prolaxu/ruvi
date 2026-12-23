//! Which Vulkan drivers to load.

/// Limits the Vulkan loader to drivers for GPUs that are actually installed.
///
/// The loader otherwise opens every installed driver to ask whether it has a
/// device, and Mesa's software and AMD drivers pull in LLVM: ~50 MB of memory
/// in every ruvi app on a machine without that hardware. Does nothing if the
/// user already chose drivers, or if a GPU's vendor is not recognized.
pub(crate) fn select_vulkan_drivers() {
    const USER_VARS: [&str; 5] = [
        "VK_LOADER_DRIVERS_SELECT",
        "VK_LOADER_DRIVERS_DISABLE",
        "VK_DRIVER_FILES",
        "VK_ICD_FILENAMES",
        "VK_ADD_DRIVER_FILES",
    ];
    if USER_VARS.iter().any(|v| std::env::var_os(v).is_some()) {
        return;
    }
    let Ok(dir) = std::fs::read_dir("/sys/class/drm") else {
        return;
    };
    let mut drivers: Vec<&str> = Vec::new();
    for entry in dir.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        // card0, card1, ... (not connectors like card1-eDP-1)
        if !name
            .strip_prefix("card")
            .is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()))
        {
            continue;
        }
        let vendor =
            std::fs::read_to_string(entry.path().join("device/vendor")).unwrap_or_default();
        let matched: &[&str] = match vendor.trim() {
            // The proprietary driver if it's installed, else the open one.
            "0x10de" if nvidia_icd_installed() => &["*nvidia*"],
            "0x10de" => &["*nouveau*"],
            "0x1002" => &["*radeon*", "*amd*"],
            "0x8086" => &["*intel*"],
            "0x1af4" => &["*virtio*"],
            "0x15ad" => &["*vmware*", "*lvp*"],
            // Unknown hardware: let the loader try everything.
            _ => return,
        };
        drivers.extend(matched);
    }
    if drivers.is_empty() {
        return;
    }
    drivers.sort_unstable();
    drivers.dedup();
    // SAFETY: called from `run` before the event loop or any ruvi thread
    // exists; apps that read the environment from other threads at startup
    // can opt out by setting any of the variables above themselves.
    #[allow(unsafe_code)]
    unsafe {
        std::env::set_var("VK_LOADER_DRIVERS_SELECT", drivers.join(","))
    };
}

fn nvidia_icd_installed() -> bool {
    ["/usr/share/vulkan/icd.d", "/etc/vulkan/icd.d"]
        .iter()
        .any(|dir| {
            std::fs::read_dir(dir).is_ok_and(|entries| {
                entries
                    .flatten()
                    .any(|e| e.file_name().to_string_lossy().starts_with("nvidia"))
            })
        })
}
