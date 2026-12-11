use crate::internal::PhysicalDeviceInfo;

pub struct VustCreateInfo {
	pub app_name: String,
	/// (Major, Minor, Patch)
	pub app_version: (u32, u32, u32),
	pub enabled_instance_extensions: Vec<String>,
	pub enabled_device_extensions: Vec<String>,
	/// Function pointer to choose a physical device
	/// 
	/// To implement your own function, look at `PhysicalDeviceFinderFunction::Custom` for more info
	pub physical_device_finder_function: PhysicalDeviceFinderFunction,
	pub surface_create_platform: SurfaceCreatePlatform,
	pub window_size: (u32, u32),
	pub vsync: bool
}

pub enum PhysicalDeviceFinderFunction {
	/// Pretty poor implementation
	/// 
	/// Just takes into account the device's VRAM and whether its discrete or integrated
	Best,
	/// Takes in an array slice of all physical devices.
	/// 
	/// Return the `PhysicalDeviceInfo` of the chosen physical device
	Custom(fn(&[PhysicalDeviceInfo]) -> PhysicalDeviceInfo)
}

impl PhysicalDeviceFinderFunction {
	fn best(physical_device_infos: &[PhysicalDeviceInfo]) -> PhysicalDeviceInfo {
		let mut scores = vec![0u32; physical_device_infos.len()];

		for i in 0..physical_device_infos.len() {
			match physical_device_infos[i].device_type {
				crate::internal::PhysicalDeviceType::Discrete => scores[i] += 100,
				crate::internal::PhysicalDeviceType::Integrated => scores[i] += 1,
				crate::internal::PhysicalDeviceType::Other => {},
			}

			let vram_gb = physical_device_infos[i].vram as f32 / 1_000_000_000.0;

			scores[i] += (vram_gb * 100.0) as u32;
		}

		let mut best = scores[0];
		let mut best_index = 0;
		for (i, score) in scores.into_iter().enumerate() {
			if score > best {
				best = score;
				best_index = i;
			} 
		}

		physical_device_infos[best_index].clone()
	}

	pub fn get_function(&self) -> fn(&[PhysicalDeviceInfo]) -> PhysicalDeviceInfo {
		match self {
			PhysicalDeviceFinderFunction::Best => PhysicalDeviceFinderFunction::best,
			PhysicalDeviceFinderFunction::Custom(func) => *func,
		}
	}
}

pub enum SurfaceCreatePlatform {
	Win32 {
		hinstance: *const std::ffi::c_void,		
		hwnd: *const std::ffi::c_void,		
	},
	Wayland {
		display: *const std::ffi::c_void,
		surface: *const std::ffi::c_void
	},

}
