#![allow(unsafe_op_in_unsafe_fn)]

pub mod create_info;

mod log;
mod internal;
mod version;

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


