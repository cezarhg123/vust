//! everything in the module is related to the vust instance on the render thread

use std::{error::Error, ffi::{CStr, CString}, str::FromStr};
use ash::{khr, vk::{self, Handle}};
use ash::ext;
use crate::{create_info::{SurfaceCreatePlatform, VustCreateInfo}, log::Log, version::Version};

pub(crate) struct Vust {
	entry: ash::Entry,
	instance: ash::Instance,

	#[cfg(debug_assertions)]
	debug_util_loader: ext::debug_utils::Instance,
	#[cfg(debug_assertions)]
	debug_messenger: vk::DebugUtilsMessengerEXT,

	physical_device: PhysicalDevice,

	device: ash::Device,
	graphics_queue: vk::Queue,
	graphics_queue_family_index: u32,

	surface_util: khr::surface::Instance,
	surface: vk::SurfaceKHR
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
				create_info.enabled_extensions
			)?;
			Log::log("Created vulkan instance");

			#[cfg(debug_assertions)]
			let (debug_util_loader, debug_messenger) = create_debug_messenger(&entry, &instance)?;
			#[cfg(debug_assertions)]
			Log::log("Created vulkan debug messenger");

			let physical_device = choose_physical_device(&instance, create_info.physical_device_finder_function.get_function());
			Log::log(&format!("Chosen physical device: {}", physical_device.info.name));

			let (device, graphics_queue, graphics_queue_family_index) = create_device_and_queue(&instance, physical_device.handle);
			Log::log("Created vulkan logical device and graphics queue");

			let (surface_util, surface) = create_surface(create_info.surface_create_platform, &entry, &instance);


			Ok(Vust {
				entry,
				instance,

				#[cfg(debug_assertions)]
				debug_util_loader,
				#[cfg(debug_assertions)]
				debug_messenger,

				physical_device,

				device,
				graphics_queue,
				graphics_queue_family_index,
				
				surface_util,
				surface
			})
		}
	}
}

impl Drop for Vust {
	fn drop(&mut self) {
		unsafe {
			self.surface_util.destroy_surface(self.surface, None);
			self.device.destroy_device(None);
			#[cfg(debug_assertions)]
			self.debug_util_loader.destroy_debug_utils_messenger(self.debug_messenger, None);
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
		enabled_extensions.push("VK_EXT_debug_utils".to_string());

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

#[cfg(debug_assertions)]
unsafe fn create_debug_messenger(entry: &ash::Entry, instance: &ash::Instance) -> Result<(ext::debug_utils::Instance, vk::DebugUtilsMessengerEXT), vk::Result> {
	let debug_util_loader = ext::debug_utils::Instance::new(entry, instance);

	let create_info = vk::DebugUtilsMessengerCreateInfoEXT::default()
		.message_severity(
			vk::DebugUtilsMessageSeverityFlagsEXT::ERROR |
			vk::DebugUtilsMessageSeverityFlagsEXT::WARNING |
			vk::DebugUtilsMessageSeverityFlagsEXT::INFO |
			vk::DebugUtilsMessageSeverityFlagsEXT::VERBOSE
		)
		.message_type(
			vk::DebugUtilsMessageTypeFlagsEXT::GENERAL |
			vk::DebugUtilsMessageTypeFlagsEXT::PERFORMANCE |
			vk::DebugUtilsMessageTypeFlagsEXT::VALIDATION
		)
		.pfn_user_callback(Some(vulkan_debug_callback));
	
	debug_util_loader.create_debug_utils_messenger(&create_info, None)
		.map(|debug_messenger| (debug_util_loader, debug_messenger))
}

/// yoinked from ash examples
#[cfg(debug_assertions)]
unsafe extern "system" fn vulkan_debug_callback(
	message_severity: vk::DebugUtilsMessageSeverityFlagsEXT,
	message_type: vk::DebugUtilsMessageTypeFlagsEXT,
	p_callback_data: *const vk::DebugUtilsMessengerCallbackDataEXT,
	_user_data: *mut std::os::raw::c_void,
) -> vk::Bool32 {
	let callback_data = *p_callback_data;
	let message_id_number = callback_data.message_id_number;

	let message_id_name = if callback_data.p_message_id_name.is_null() {
		std::borrow::Cow::from("")
	} else {
		std::ffi::CStr::from_ptr(callback_data.p_message_id_name).to_string_lossy()
	};

	let message = if callback_data.p_message.is_null() {
		std::borrow::Cow::from("")
	} else {
		std::ffi::CStr::from_ptr(callback_data.p_message).to_string_lossy()
	};

	let msg= format!(
		"[VULKAN CALLBACK] {message_severity:?}:\n{message_type:?} [{message_id_name} ({message_id_number})] : {message}\n",
	);

	Log::log(&msg);

	vk::FALSE
}

#[derive(Debug, Clone)]
pub enum PhysicalDeviceType {
	Discrete,
	Integrated,
	Other
}

/// Struct to hold basic info about a physical device
#[derive(Debug, Clone)]
pub struct PhysicalDeviceInfo {
	pub vendor_id: u32,
	pub device_id: u32,
	pub name: String,
	pub device_type: PhysicalDeviceType,
	pub vram: u64
}

pub struct PhysicalDevice {
	pub handle: vk::PhysicalDevice,
	pub info: PhysicalDeviceInfo
}

unsafe fn choose_physical_device(instance: &ash::Instance, finder_func: fn(&[PhysicalDeviceInfo]) -> PhysicalDeviceInfo) -> PhysicalDevice {
	let physical_devices = instance.enumerate_physical_devices().unwrap();

	let physical_device_infos: Vec<PhysicalDeviceInfo> = physical_devices.iter().map(|physical_device| {
		let device_properties = instance.get_physical_device_properties(*physical_device);
		let device_memory_properties = instance.get_physical_device_memory_properties(*physical_device);
		
		let mut vram = 0;

		for heap in device_memory_properties.memory_heaps {
			if heap.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL) {
				vram += heap.size;
			}
		}

		let name = CStr::from_ptr(&device_properties.device_name[0] as *const i8);
		let name = String::from(name.to_str().unwrap());

		let physical_device_type = match device_properties.device_type {
			vk::PhysicalDeviceType::DISCRETE_GPU => PhysicalDeviceType::Discrete,
			vk::PhysicalDeviceType::INTEGRATED_GPU => PhysicalDeviceType::Integrated,
			_ => PhysicalDeviceType::Other
		};

		PhysicalDeviceInfo {
			vendor_id: device_properties.vendor_id,
			device_id: device_properties.device_id,
			name,
			device_type: physical_device_type,
			vram
		}
	}).collect();

	let chosen_device_info = finder_func(&physical_device_infos);

	PhysicalDevice {
		handle: physical_devices.into_iter().find(|physical_device| {
			let properties = instance.get_physical_device_properties(*physical_device);
	
			properties.vendor_id == chosen_device_info.vendor_id && properties.device_id == chosen_device_info.device_id
		}).unwrap(),
		info: chosen_device_info
	}
}

unsafe fn create_device_and_queue(instance: &ash::Instance, physical_device_handle: vk::PhysicalDevice) -> (ash::Device, vk::Queue, u32) {
	let queue_families = instance.get_physical_device_queue_family_properties(physical_device_handle);

	let (graphics_queue_family_index, _) = queue_families
		.into_iter()
		.enumerate()
		.find(|(index, queue_family)| queue_family.queue_flags.contains(vk::QueueFlags::GRAPHICS))
		.unwrap();

	let graphics_queue_family_index = graphics_queue_family_index as u32;

	let enabled_device_extensions = [
		CString::new("VK_KHR_swapchain").unwrap()
	];
	let enabled_device_extension_ptrs: Vec<*const i8> = enabled_device_extensions.iter().map(|ext| ext.as_ptr()).collect();

	let queue_create_infos = vec![
		vk::DeviceQueueCreateInfo::default()
			.queue_family_index(graphics_queue_family_index)
			.queue_priorities(&[1.0])
	];

	let physical_device_features = instance.get_physical_device_features(physical_device_handle);

	let device = instance.create_device(
		physical_device_handle,
		&vk::DeviceCreateInfo::default()
			.queue_create_infos(&queue_create_infos)
			.enabled_extension_names(&enabled_device_extension_ptrs)
			.enabled_features(&physical_device_features),
		None
	).unwrap();

	let queue = device.get_device_queue(graphics_queue_family_index, 0);

	(device, queue, graphics_queue_family_index)
}

unsafe fn create_surface(surface_create_platform: SurfaceCreatePlatform, entry: &ash::Entry, instance: &ash::Instance) -> (khr::surface::Instance, vk::SurfaceKHR) {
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

	(surface_util, surface)
}
