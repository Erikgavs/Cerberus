#[derive(Debug)]
pub struct PackageUpdate {
    pub name: String,
    pub installed_version: String,
    pub available_version: String,
}
