use std::error::Error;
use ash::{ext, vk};
use crate::log::Log;

pub struct DebugUtilMessenger {
	loader: ext::debug_utils::Instance,
	handle: vk::DebugUtilsMessengerEXT,

	destroyed: bool
}

impl DebugUtilMessenger {
	pub unsafe fn new(entry: &ash::Entry, instance: &ash::Instance) -> Result<DebugUtilMessenger, Box<dyn Error>> {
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
		
		let debug_util_messenger = debug_util_loader.create_debug_utils_messenger(&create_info, None)?;
		Log::log("Created vulkan debug messenger");

		Ok(DebugUtilMessenger {
			loader: debug_util_loader,
			handle: debug_util_messenger,

			destroyed: false
		})
	}

	pub unsafe fn destroy(&mut self) {
		self.loader.destroy_debug_utils_messenger(self.handle, None);
		self.destroyed = true;
	}
}

impl Drop for DebugUtilMessenger {
	fn drop(&mut self) {
		if !self.destroyed {
			Log::log(&format!("Debug util messenger {:#?} dropped but not destroyed", self.handle));
			panic!();
		}
	}
}

/// yoinked from ash examples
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
