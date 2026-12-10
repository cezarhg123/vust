use std::ffi::CStr;
use ash::{khr, vk};
use crate::{internal::REQUIRED_VK_EXTENSIONS, log::Log};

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

impl PhysicalDevice {
	pub unsafe fn new(instance: &ash::Instance, finder_func: fn(&[PhysicalDeviceInfo]) -> PhysicalDeviceInfo) -> PhysicalDevice {
		let physical_devices = instance.enumerate_physical_devices().unwrap();
		
		// filter out physical devices with no support for required extensions
		let physical_devices: Vec<vk::PhysicalDevice> = physical_devices.into_iter().filter(|physical_device| {
			let supported_extensions = instance.enumerate_device_extension_properties(*physical_device).unwrap_or_default();

			for required_extension in REQUIRED_VK_EXTENSIONS {
				let mut has_this_extension = false;
				for extension in &supported_extensions {
					let extension_name = extension.extension_name_as_c_str().unwrap();

					if extension_name == required_extension {
						has_this_extension = true;
						break;
					}
				}

				if !has_this_extension {
					return false;
				}
			}

			true
		}).collect();
	
		let physical_device_infos: Vec<PhysicalDeviceInfo> = physical_devices.iter().map(|physical_device| {
			let device_properties = instance.get_physical_device_properties(*physical_device);
			let device_memory_properties = instance.get_physical_device_memory_properties(*physical_device);
			
			// find total vram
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
		Log::log(&format!("Chosen physical device: {}", chosen_device_info.name));
	
		PhysicalDevice {
			handle: physical_devices.into_iter().find(|physical_device| {
				let properties = instance.get_physical_device_properties(*physical_device);
		
				properties.vendor_id == chosen_device_info.vendor_id && properties.device_id == chosen_device_info.device_id
			}).unwrap(),
			info: chosen_device_info
		}
	}
}
