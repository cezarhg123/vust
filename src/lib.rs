#![allow(unsafe_op_in_unsafe_fn)]

pub mod version;
pub mod internal;
pub mod create_info;
pub mod log;

use std::ffi::CStr;
use crate::{create_info::VustCreateInfo, internal::Vust, log::Log, version::Version};

pub struct VustHandle {

}

impl VustHandle {
	pub fn new(create_info: VustCreateInfo) -> VustHandle {
		Log::init();

		let vust = Vust::new(create_info).unwrap();

		Self {

		}
	}
}


