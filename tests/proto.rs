use glfw::{Context, fail_on_errors};
use vust::{VustHandle, create_info::VustCreateInfo};

#[test]
fn proto() {
	let mut glfw = glfw::init(glfw::fail_on_errors!()).unwrap();
	glfw.window_hint(glfw::WindowHint::ClientApi(glfw::ClientApiHint::NoApi));

	let (mut window, _) = glfw.create_window(800, 600, "Vust Proto Test", glfw::WindowMode::Windowed).unwrap();

	let vust_create_info = VustCreateInfo {
		app_name: "Proto Test".to_string(),
		app_version: (0, 0, 0),
		enabled_instance_extensions: glfw.get_required_instance_extensions().unwrap(),
		enabled_device_extensions: Vec::new(),
		physical_device_finder_function: vust::create_info::PhysicalDeviceFinderFunction::Best,
		surface_create_platform: vust::create_info::SurfaceCreatePlatform::Wayland {
			display: glfw.get_wayland_display().cast_const(),
			surface: window.get_wayland_window().cast_const()
		},
		window_size: (window.get_framebuffer_size().0 as u32, window.get_framebuffer_size().1 as u32),
		vsync: false
	};

	let vust = VustHandle::new(vust_create_info);

	while !window.should_close() {
		glfw.poll_events();
	}
}
