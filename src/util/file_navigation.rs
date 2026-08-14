use crate::*;

pub const STD_PATH_PREFIX: &str = "<std>/";

pub fn is_std_path(
	path: &str)
	-> bool
{ panic!("STUB: not implemented") }

pub fn filename_validate_relative(
	report: &mut diagn::Report,
	span: diagn::Span,
	filename: &str)
	-> Result<(), ()>
{ panic!("STUB: not implemented") }

pub fn filename_navigate(
	report: &mut diagn::Report,
	span: diagn::Span,
	current: &str,
	relative: &str)
	-> Result<String, ()>
{ panic!("STUB: not implemented") }