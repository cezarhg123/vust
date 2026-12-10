use ash::{khr, vk};

pub(super) struct Swapchain {
	loader: khr::swapchain::Device,
	handle: vk::SwapchainKHR,
	format: vk::SurfaceFormatKHR,
	extent: vk::Extent2D,
	images: Vec<vk::Image>,
	views: Vec<vk::ImageView>
}

impl Swapchain {
}
