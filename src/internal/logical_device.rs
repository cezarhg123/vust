use std::ffi::CString;
use ash::vk;
use crate::{internal::{physical_device::PhysicalDevice, queue::Queue}, log::Log};

pub struct LogicalDevice {
	pub handle: ash::Device,
	queue: Queue,

	destroyed: bool
}

impl LogicalDevice {
	pub unsafe fn new(
		instance: &ash::Instance,
		physical_device: &PhysicalDevice,
		enabled_features: vk::PhysicalDeviceFeatures,
		enabled_extensions: &[CString],
		queue_family_index: u32
	) -> LogicalDevice {
		let enabled_device_extension_ptrs: Vec<*const i8> = enabled_extensions.iter().map(|ext| ext.as_ptr()).collect();
	
		let queue_create_infos = vec![
			vk::DeviceQueueCreateInfo::default()
				.queue_family_index(queue_family_index)
				.queue_priorities(&[1.0])
		];
	
		let device = instance.create_device(
			physical_device.handle,
			&vk::DeviceCreateInfo::default()
				.queue_create_infos(&queue_create_infos)
				.enabled_extension_names(&enabled_device_extension_ptrs)
				.enabled_features(&enabled_features),
			None
		).unwrap();
	
		let queue = device.get_device_queue(queue_family_index, 0);

		LogicalDevice {
			handle: device,
			queue: Queue {
				handle: queue,
				family_index: queue_family_index
			},

			destroyed: false
		}
	}

	pub unsafe fn destroy_device(&mut self) {
		unsafe {
			self.handle.destroy_device(None);
			self.destroyed = true;
		}
	}
}

impl Drop for LogicalDevice {
	fn drop(&mut self) {
		if !self.destroyed {
			Log::log(&format!("Logical device [{:#?}] dropped but not destroyed", self.handle.handle()));
			panic!();
		}
	}
}
