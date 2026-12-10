use ash::vk;
use crate::internal::{physical_device::PhysicalDevice, surface::Surface};

pub struct Queue {
	pub handle: vk::Queue,
	pub family_index: u32
}

// just find a queue with that has support for graphics, transfers and can present
// later on i might make this smarter by finding separate queues and splitting the work
pub unsafe fn find_queue_family_index(instance: &ash::Instance, physical_device: &PhysicalDevice, surface: &Surface) -> Option<u32> {
	let queue_families = instance.get_physical_device_queue_family_properties(physical_device.handle);

	let mut queue_family_index = -1;

	for i in 0..queue_families.len() {
		let can_present = surface.loader.get_physical_device_surface_support(physical_device.handle, i as u32, surface.handle)
			.unwrap_or(false);

		// according to vulkan spec, a queue family which supports graphics, implicitly supports transfers
		if queue_families[i].queue_flags.contains(vk::QueueFlags::GRAPHICS) && can_present {
			queue_family_index = i as i32;
			
			break;
		}
	}

	if queue_family_index < 0 {
		None
	} else {
		Some(queue_family_index as u32)
	}
}
