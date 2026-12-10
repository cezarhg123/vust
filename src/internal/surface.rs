use ash::{khr, vk};
use crate::{create_info::SurfaceCreatePlatform, log::Log};

pub struct Surface {
	pub loader: khr::surface::Instance,
	pub handle: vk::SurfaceKHR,

	destroyed: bool
}

impl Surface {
	pub unsafe fn new(surface_create_platform: SurfaceCreatePlatform, entry: &ash::Entry, instance: &ash::Instance) -> Surface {
		let surface_util = khr::surface::Instance::new(entry, instance);
	
		let surface = match surface_create_platform {
			SurfaceCreatePlatform::Win32 { hinstance, hwnd } => {
				let win32_surface_util = khr::win32_surface::Instance::new(&entry, &instance);
			
				let surface = win32_surface_util.create_win32_surface(
					&vk::Win32SurfaceCreateInfoKHR::default()
						.hinstance(hinstance as isize)
						.hwnd(hwnd as isize),
						None
				).unwrap();
				Log::log("Created win32 vulkan surface");
				surface
			},
			SurfaceCreatePlatform::Wayland { display, surface } => {
				let wayland_surface_util = khr::wayland_surface::Instance::new(&entry, &instance);
	
				let surface = wayland_surface_util.create_wayland_surface(
					&vk::WaylandSurfaceCreateInfoKHR::default()
						.display(display.cast_mut())
						.surface(surface.cast_mut()),
					None
				).unwrap();
				Log::log("Created wayland vulkan surface");
				surface
			},
		};
	
		Surface {
			loader: surface_util,
			handle: surface,

			destroyed: false
		}
	}

	pub unsafe fn destroy(&mut self) {
		self.loader.destroy_surface(self.handle, None);
		self.destroyed = true;
	}
}

impl Drop for Surface {
	fn drop(&mut self) {
		if !self.destroyed {
			Log::log(&format!("Surface {:#?} dropped but not destroyed", self.handle));
			panic!();
		}
	}
}
