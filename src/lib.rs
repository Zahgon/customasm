pub mod asm;
pub mod diagn;
pub mod expr;
pub mod syntax;
pub mod util;

#[cfg(test)]
pub mod test;

#[cfg(any(test, target_arch="wasm32"))]
pub mod driver;

#[cfg(target_arch="wasm32")]
pub mod webasm;

pub fn assemble_str_to_binary(
	src: &str)
	-> (Option<Vec<u8>>, diagn::Report)
{ panic!("STUB: not implemented") }