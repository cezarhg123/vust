//! everything in the module is related to the vust instance on the render thread

#[cfg(debug_assertions)]
mod debug_util;

mod swapchain;
mod physical_device;
mod logical_device;
mod surface;
mod queue;

pub use physical_device::{PhysicalDeviceInfo, PhysicalDeviceType};
use std::{error::Error, ffi::{CStr, CString}, str::FromStr};
use ash::{khr, vk::{self, Handle}};
use ash::ext;
#[cfg(debug_assertions)]
use crate::internal::debug_util::DebugUtilMessenger;
use crate::{create_info::{SurfaceCreatePlatform, VustCreateInfo}, internal::{logical_device::LogicalDevice, physical_device::PhysicalDevice, surface::Surface, swapchain::Swapchain}, log::Log, version::Version};

/// Required vulkan extensions the physical device needs to have
pub const REQUIRED_VK_EXTENSIONS: [&CStr; 1] = [
	khr::swapchain::NAME
];

pub(crate) struct Vust {
	entry: ash::Entry,
	instance: ash::Instance,

	#[cfg(debug_assertions)]
	debug_util_messenger: DebugUtilMessenger,

	surface: Surface,

	physical_device: PhysicalDevice,

	device: LogicalDevice,

	swapchain: Swapchain
}

impl Vust {
	pub const NAME: &'static str = "Vust";
	pub const C_NAME: &'static CStr = unsafe {
		CStr::from_bytes_with_nul_unchecked(b"Vust\0")
	};

	pub const VERSION: Version = Version::new();

	pub fn new(create_info: VustCreateInfo) -> Result<Vust, Box<dyn Error>> {
		unsafe {
			let entry = ash::Entry::load()?;
			Log::log("Loaded ash entry");

			let instance = create_vk_instance(
				&entry,
				create_info.app_name,
				vk::make_api_version(
					0,
					create_info.app_version.0,
					create_info.app_version.1,
					create_info.app_version.2,
				),
				create_info.enabled_instance_extensions
			)?;
			Log::log("Created vulkan instance");

			#[cfg(debug_assertions)]
			let debug_util_messenger = DebugUtilMessenger::new(&entry, &instance)?;

			let surface = Surface::new(create_info.surface_create_platform, &entry, &instance);
			
			let physical_device = PhysicalDevice::new(&instance, create_info.physical_device_finder_function.get_function());

			let queue_family_index = queue::find_queue_family_index(&instance, &physical_device, &surface);
			let queue_family_index = match queue_family_index {
				Some(i) => i,
				None => {
					return Err("No valid queue family exists".into());
				}
			};
			Log::log(&format!("Using queue family: {queue_family_index}"));

			let enabled_device_extensions = [
				REQUIRED_VK_EXTENSIONS.map(|ext| ext.to_owned()).to_vec(),
				create_info.enabled_device_extensions
					.iter()
					.map(|ext| CString::from_str(ext.as_str()).unwrap())
					.collect::<Vec<CString>>()
			].concat();

			let device = LogicalDevice::new(
				&instance,
				&physical_device,
				vk::PhysicalDeviceFeatures::default(),
				&enabled_device_extensions,
				queue_family_index
			);
			Log::log(&format!("Created vulkan logical device"));

			let swapchain = Swapchain::new(
				&instance,
				&device.handle,
				&physical_device,
				&surface,
				create_info.window_size,
				create_info.vsync
			)?;

			Ok(Vust {
				entry,
				instance,

				#[cfg(debug_assertions)]
				debug_util_messenger,

				surface,

				physical_device,

				device,

				swapchain
			})
		}
	}
}

impl Drop for Vust {
	fn drop(&mut self) {
		unsafe {
			self.swapchain.destroy_swapchain();
			self.device.destroy_device();
			self.surface.destroy();
			#[cfg(debug_assertions)]
			self.debug_util_messenger.destroy();
			self.instance.destroy_instance(None);
		}	
	}
}

fn create_vk_instance(
	entry: &ash::Entry,
	app_name: String,
	app_vk_version: u32,
	mut enabled_extensions: Vec<String>
) -> Result<ash::Instance, vk::Result> {
	let app_name = CString::from_str(&app_name).unwrap();
	let app_info = vk::ApplicationInfo::default()
		.application_name(&app_name)
		.application_version(app_vk_version)
		.engine_name(Vust::C_NAME)
		.engine_version(Vust::VERSION.to_vk_version())
		.api_version(vk::make_api_version(0, 1, 3, 0));

	
	let mut enabled_layers: Vec<String> = Vec::new();

	// enable debug utils and validation layers in debug build
	#[cfg(debug_assertions)] {
		enabled_extensions.push(ext::debug_utils::NAME.to_str().unwrap().to_string());

		enabled_layers.push("VK_LAYER_KHRONOS_validation".to_string());
	}

	Log::log("Enabled Extensions: ");
	for ext in &enabled_extensions {
		Log::log(&format!("\t{}", ext));
	}

	Log::log("Enabled Layers: ");
	for layer in &enabled_layers {
		Log::log(&format!("\t{}", layer));
	}

	unsafe {
		let enabled_extensions: Vec<CString> = enabled_extensions.into_iter()
			.map(|ext| CString::from_str(&ext).unwrap())
			.collect();

		let enabled_extension_ptrs: Vec<*const i8> = enabled_extensions.iter()
			.map(|ext| ext.as_ptr())
			.collect();

		let enabled_layers: Vec<CString> = enabled_layers.into_iter()
			.map(|layer| CString::from_str(&layer).unwrap())
			.collect();
	
		let enabled_layers_ptrs: Vec<*const i8> = enabled_layers.iter()
			.map(|layer| layer.as_ptr())
			.collect();

		entry.create_instance(
			&vk::InstanceCreateInfo::default()
				.application_info(&app_info)
				.enabled_extension_names(&enabled_extension_ptrs)
				.enabled_layer_names(&enabled_layers_ptrs),
			None
		)
	}
}
