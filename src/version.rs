use ash::vk;

pub struct Version {
    major: usize,
    minor: usize,
    patch: usize
}

impl Version {
    pub(crate) const fn new() -> Self {
        let mut major = 0;
        let major_str = env!("CARGO_PKG_VERSION_MAJOR").as_bytes();
        
        let mut i = 0;
        while i < major_str.len() {
            let digit = major_str[i] - 48;

            major += 10usize.pow((major_str.len() - i - 1) as u32) * digit as usize;
            i += 1;
        }

        let mut minor = 0;
        let minor_str = env!("CARGO_PKG_VERSION_MINOR").as_bytes();
        
        i = 0;
        while i < minor_str.len() {
            let digit = minor_str[i] - 48;

            minor += 10usize.pow((minor_str.len() - i - 1) as u32) * digit as usize;
            i += 1;
        }

        let mut patch = 0;
        let patch_str = env!("CARGO_PKG_VERSION_PATCH").as_bytes();
        
        i = 0;
        while i < patch_str.len() {
            let digit = patch_str[i] - 48;

            patch += 10usize.pow((patch_str.len() - i - 1) as u32) * digit as usize;
            i += 1;
        }


        // check vk::make_api_version limits
        assert!(major < 128, "major version (x._._) is bigger than 127 (vulkan limit)");
        assert!(minor < 1024, "minor version (_.x._) is bigger than 1023 (vulkan limit)");
        assert!(patch < 4096, "patch version (_._.x) is bigger than 4095 (vulkan limit)");

        Self {
            major,
            minor,
            patch
        }
    }

    pub const fn to_string(&self) -> &'static str {
        env!("CARGO_PKG_VERSION")
    }

    pub const fn to_vk_version(&self) -> u32 {
        vk::make_api_version(0, self.major as u32, self.minor as u32, self.patch as u32)
    }
}
