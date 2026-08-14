use crate::*;

include!(concat!(env!("OUT_DIR"), "/std_files.rs"));

#[unsafe(no_mangle)]
pub unsafe extern "C" fn wasm_assemble(
	format_str: *const String,
	src: *mut String)
	-> *mut String
{ panic!("STUB: not implemented") }

#[unsafe(no_mangle)]
pub unsafe extern "C" fn wasm_get_version() -> *mut String
{ panic!("STUB: not implemented") }

#[unsafe(no_mangle)]
pub unsafe extern "C" fn wasm_string_new(len: u32) -> *mut String
{ panic!("STUB: not implemented") }

pub unsafe fn wasm_string_new_with<S>(s: S) -> *mut String
where S: Into<String>
{ panic!("STUB: not implemented") }

#[unsafe(no_mangle)]
pub unsafe extern "C" fn wasm_string_drop(s: *mut String)
{ panic!("STUB: not implemented") }

#[unsafe(no_mangle)]
pub unsafe extern "C" fn wasm_string_get_len(s: *mut String) -> u32
{ panic!("STUB: not implemented") }

#[unsafe(no_mangle)]
pub unsafe extern "C" fn wasm_string_get_byte(s: *mut String, index: u32) -> u8
{ panic!("STUB: not implemented") }

#[unsafe(no_mangle)]
pub unsafe extern "C" fn wasm_string_set_byte(s: *mut String, index: u32, value: u8)
{ panic!("STUB: not implemented") }