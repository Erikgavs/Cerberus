#[derive(Debug)]
pub struct PackageUpdate {
    pub name: String,
    pub installed_version: String,
    pub available_version: String,
}

/// Kernel information detected on the system
#[derive(Debug)]
pub struct KernelInfo {
    /// Release string of the currently running kernel
    pub running_release: String,
    /// Kernel packages found in the local pacman database
    pub installed_kernels: Vec<InstalledKernel>,
}

/// Results collected during one pre-update scan
#[derive(Debug)]
pub struct SystemScan {
    /// Updates available from the synchronized repositories
    pub updates: Vec<PackageUpdate>,
    /// Running and installed kernel information
    pub kernel: KernelInfo,
    /// Synchronization error, if repository metadata could not be refreshed
    pub update_error: Option<String>,
}

/// An installed kernel package and its detected family
#[derive(Debug)]
pub struct InstalledKernel {
    /// Pacman package name, for example linux-lts
    pub package_name: String,
    /// Version recorded in the local pacman database
    pub version: String,
    /// Kernel family used to apply profile-specific rules
    pub family: KernelFamily,
}

/// Kernel families that Cerberus can distinguish
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KernelFamily {
    Mainline,
    Lts,
    Zen,
    Hardened,
    Custom,
}

#[derive(Debug)]
pub struct DiskSpace {
    pub mount_point: String,
    pub available_kib: u64,
    pub used_percent: u8,
}
