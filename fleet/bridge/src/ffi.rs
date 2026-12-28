//! Tiny C ABI loaded by the Godot GDExtension shim.

use crate::godot::GodotVulkanAdapter;
use std::cell::RefCell;
use std::ffi::{CString, c_char};

thread_local! { static ERROR: RefCell<CString> = RefCell::new(CString::default()); }

#[unsafe(no_mangle)]
pub extern "C" fn fleet_bridge_abi_version() -> u32 {
	1
}

#[unsafe(no_mangle)]
pub extern "C" fn fleet_bridge_godot_vulkan_available() -> i32 {
	match GodotVulkanAdapter::open() {
		Ok(_) => 1,
		Err(error) => {
			let message = CString::new(error.to_string().replace('\0', " ")).expect("NULs replaced");
			ERROR.with(|slot| *slot.borrow_mut() = message);
			-1
		}
	}
}

#[unsafe(no_mangle)]
pub extern "C" fn fleet_bridge_error() -> *const c_char {
	ERROR.with(|slot| slot.borrow().as_ptr())
}
