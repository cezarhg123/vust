use std::error::Error;
use ash::vk;
use crate::internal::{physical_device::PhysicalDevice, surface::Surface};

pub struct SwapchainSupport {
	pub capabilities: vk::SurfaceCapabilitiesKHR,
	pub formats: Vec<vk::SurfaceFormatKHR>
}

impl SwapchainSupport {
	pub unsafe fn query(surface: &Surface, physical_device: &PhysicalDevice) -> Result<SwapchainSupport, Box<dyn Error>> {
		Ok(SwapchainSupport {
			capabilities: surface.loader.get_physical_device_surface_capabilities(physical_device.handle, surface.handle)?,
			formats: surface.loader.get_physical_device_surface_formats(physical_device.handle, surface.handle)?
		})
	}

	pub fn get_surface_format(&self) -> Result<vk::SurfaceFormatKHR, Box<dyn Error>>{
		let preferred_formats = [
			vk::Format::R8G8B8A8_SRGB,
			vk::Format::B8G8R8A8_SRGB
		];

		for preffered_format in preferred_formats {
			for format in &self.formats {
				if format.format == preffered_format && format.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR {
					return Ok(*format);
				}
			}
		}

		Err(format!("Surface doesn't support required formats\nWanted formats: {preferred_formats:#?}\nSurface formats: {:#?}", self.formats).into())
	}

	pub fn get_image_count(&self) -> u32 {
		let wanted = self.capabilities.min_image_count + 1;

		if self.capabilities.max_image_count > 0 {
			wanted.min(self.capabilities.max_image_count)
		} else {
			wanted
		}
	}
}
