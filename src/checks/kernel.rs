use crate::model::{InstalledKernel, KernelFamily, KernelInfo};
use alpm::{Alpm, Package};
use std::fs;

pub fn detect_running_kernel() -> Result<String, String> {
    // Read the release string of the currently running kernel
    let release = fs::read_to_string("/proc/sys/kernel/osrelease")
        .map_err(|error| format!("Could not read the running kernel release: {error}"))?;

    // Remove the trailing newline and return an owned String
    let release = release.trim();

    if release.is_empty() {
        return Err("The running kernel release is empty".to_owned());
    }

    Ok(release.to_owned())
}

pub fn collect_kernel_info(alpm: &Alpm) -> Result<KernelInfo, String> {
    let running_release = detect_running_kernel()?;
    let mut installed_kernels = Vec::new();

    // Inspect installed package records, not repository update output
    for package in alpm.localdb().pkgs() {
        let Some(family) = kernel_family(package) else {
            continue;
        };

        installed_kernels.push(InstalledKernel {
            package_name: package.name().to_owned(),
            version: package.version().to_string(),
            family,
        });
    }

    Ok(KernelInfo {
        running_release,
        installed_kernels,
    })
}

fn kernel_family(package: &Package) -> Option<KernelFamily> {
    match package.name() {
        "linux" => Some(KernelFamily::Mainline),
        "linux-lts" => Some(KernelFamily::Lts),
        "linux-zen" => Some(KernelFamily::Zen),
        "linux-hardened" => Some(KernelFamily::Hardened),
        _ if contains_kernel_image(package) => Some(KernelFamily::Custom),
        _ => None,
    }
}

fn contains_kernel_image(package: &Package) -> bool {
    package.files().files().iter().any(|file| {
        let path = file.name().strip_prefix(b"/").unwrap_or(file.name());
        path.starts_with(b"usr/lib/modules/") && path.ends_with(b"/vmlinuz")
    })
}
