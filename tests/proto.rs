use glfw::fail_on_errors;
use vust::{VustHandle, create_info::VustCreateInfo};

#[test]
fn proto() {
	let mut glfw = glfw::init(glfw::fail_on_errors!()).unwrap();

	let (window, _) = glfw.create_window(800, 600, "Vust Proto Test", glfw::WindowMode::Windowed).unwrap();

	let vust_create_info = VustCreateInfo {
		app_name: "Proto Test".to_string(),
		app_version: (0, 0, 0),
		enabled_extensions: glfw.get_required_instance_extensions().unwrap(),
		physical_device_finder_function: vust::create_info::PhysicalDeviceFinderFunction::Best
	};
	let vust = VustHandle::new(vust_create_info);
}
