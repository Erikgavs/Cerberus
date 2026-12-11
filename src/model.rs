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

/// An installed kernel package and its detected family
#[derive(Debug)]
pub struct InstalledKernel {
    /// Pacman package name, for example linux-t2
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
    T2,
    Custom,
}
