mod support;

use std::error::Error;

use ash::{khr, vk};

use crate::{internal::{physical_device::PhysicalDevice, surface::Surface, swapchain::support::SwapchainSupport}, log::Log};

pub(super) struct Swapchain {
	loader: khr::swapchain::Device,
	handle: vk::SwapchainKHR,
	format: vk::SurfaceFormatKHR,

	extent: vk::Extent2D,
	vsync: bool,

	images: Vec<vk::Image>,
	views: Vec<vk::ImageView>,

	destroyed: bool,

	instance: ash::Instance,
	device: ash::Device
}

impl Swapchain {
	pub unsafe fn new(
		instance: &ash::Instance,
		device: &ash::Device,
		physical_device: &PhysicalDevice,
		surface: &Surface,
		window_extent: (u32, u32),
		vsync: bool
	) -> Result<Swapchain, Box<dyn Error>> {
		Swapchain::build(
			instance,
			device,
			physical_device,
			surface,
			window_extent,
			vsync,
			vk::SwapchainKHR::null()
		)
	}

	pub unsafe fn recreate(
		&mut self,
		physical_device: &PhysicalDevice,
		surface: &Surface,
		window_extent: (u32, u32),
		vsync: bool
	) -> Result<(), Box<dyn Error>> {
		let new_swapchain = Swapchain::build(
			&self.instance,
			&self.device,
			physical_device,
			surface,
			window_extent,
			vsync,
			self.handle
		)?;

		self.destroy_swapchain();

		*self = new_swapchain;

		Ok(())
	}

	pub unsafe fn destroy_swapchain(&mut self) {
		for view in &self.views {
			self.device.destroy_image_view(*view, None);
		}

		self.loader.destroy_swapchain(self.handle, None);
		self.destroyed = true;
	}

	unsafe fn build(
		instance: &ash::Instance,
		device: &ash::Device,
		physical_device: &PhysicalDevice,
		surface: &Surface,
		window_extent: (u32, u32),
		vsync: bool,
		old_swapchain: vk::SwapchainKHR
	) -> Result<Swapchain, Box<dyn Error>> {
		let support = SwapchainSupport::query(surface, physical_device)?;

		let format = support.get_surface_format()?;
		let present_mode = if vsync {
			vk::PresentModeKHR::FIFO
		} else {
			vk::PresentModeKHR::IMMEDIATE
		};

		let extent = vk::Extent2D::default()
			.width(window_extent.0.clamp(support.capabilities.min_image_extent.width, support.capabilities.max_image_extent.width))
			.height(window_extent.1.clamp(support.capabilities.min_image_extent.height, support.capabilities.max_image_extent.height));

		let create_info = vk::SwapchainCreateInfoKHR::default()
			.surface(surface.handle)
			.min_image_count(support.get_image_count())
			.image_format(format.format)
			.image_color_space(format.color_space)
			.image_array_layers(1)
			.image_extent(extent)
			.image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
			.image_sharing_mode(vk::SharingMode::EXCLUSIVE)
			.composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE) // maybe make this changeable sometime
			.pre_transform(support.capabilities.current_transform)
			.present_mode(present_mode)
			.clipped(true)
			.old_swapchain(old_swapchain);

		let loader = khr::swapchain::Device::new(instance, device);
		let handle = loader.create_swapchain(&create_info, None)?;

		let images = match loader.get_swapchain_images(handle) {
			Ok(images) => images,
			Err(err) => {
				loader.destroy_swapchain(handle, None);
				return Err(err.into());
			}
		};

		let views = images.iter().map(|image| {
			device.create_image_view(
				&vk::ImageViewCreateInfo::default()
					.image(*image)
					.view_type(vk::ImageViewType::TYPE_2D)
					.format(format.format)
					.components(vk::ComponentMapping::default()) // identity
					.subresource_range(
						vk::ImageSubresourceRange::default()
							.aspect_mask(vk::ImageAspectFlags::COLOR)
							.base_mip_level(0)
							.level_count(1)
							.base_array_layer(0)
							.layer_count(1)
					),
				None
			).unwrap()
		}).collect::<Vec<vk::ImageView>>();

		Log::log(&format!(
			"Created swapchain: {}x{}, {:#?}, {} images",
			window_extent.0, window_extent.1, present_mode, images.len()
		));

		Ok(Swapchain {
			loader,
			handle,
			format,

			extent,
			vsync,

			images,
			views,

			destroyed: false,

			instance: instance.clone(),
			device: device.clone()
		})
	}
}

impl Drop for Swapchain {
	fn drop(&mut self) {
		if !self.destroyed {
			Log::log(&format!("Swapchain {:#?} dropped but not destroyed", self.handle));
		}
	}
}
