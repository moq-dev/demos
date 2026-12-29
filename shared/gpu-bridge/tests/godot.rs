#![cfg(target_os = "linux")]
//! Hardware-only probe. `just fleet-bridge-gpu` runs this with `--ignored`.

use std::process::Command;

#[test]
#[ignore = "requires Godot 4 Forward+, Weston, and a Vulkan GPU"]
fn godot_forward_plus_exposes_observed_handles() {
	let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("godot-probe.sh");
	let output = Command::new(script).output().expect("run Godot Vulkan probe");
	assert!(
		output.status.success(),
		"Godot probe failed\nstdout={}\nstderr={}",
		String::from_utf8_lossy(&output.stdout),
		String::from_utf8_lossy(&output.stderr)
	);
	let stdout = String::from_utf8_lossy(&output.stdout);
	assert!(stdout.contains("rendering_device=<RenderingDevice#"), "{stdout}");
	assert!(stdout.contains("vk_image="), "{stdout}");
	assert!(stdout.contains("vk_queue="), "{stdout}");
	assert!(stdout.contains("usage_bits="), "{stdout}");
	assert!(stdout.contains("external_semaphore_api=false"), "{stdout}");
	assert!(
		stdout.contains("main_rendering_device_submit_sync=unsupported_local_device_only"),
		"{stdout}"
	);
}
