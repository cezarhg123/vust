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

		let vust = match Vust::new(create_info) {
			Ok(v) => v,
			Err(err) => {
				Log::log(&err.to_string());
				panic!();
			}
		};

		Self {

		}
	}
}


