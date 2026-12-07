pub struct VustCreateInfo {
    pub app_name: String,
    /// (Major, Minor, Patch)
    pub app_version: (u32, u32, u32),
    pub enabled_extensions: Vec<String>
}
