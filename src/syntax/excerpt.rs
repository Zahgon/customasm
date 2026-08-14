use crate::*;

pub fn excerpt_as_string_contents(
	report: &mut diagn::Report,
	span: diagn::Span,
	excerpt: &str)
	-> Result<String, ()>
{ panic!("STUB: not implemented") }

pub fn unescape_string(
	report: &mut diagn::Report,
	span: diagn::Span,
	original_str: &str)
	-> Result<String, ()>
{ panic!("STUB: not implemented") }

pub fn excerpt_as_usize(
	report: &mut diagn::Report,
	span: diagn::Span,
	excerpt: &str)
	-> Result<usize, ()>
{ panic!("STUB: not implemented") }

pub fn excerpt_as_bigint(
	report: Option<&mut diagn::Report>,
	span: diagn::Span,
	excerpt: &str)
	-> Result<util::BigInt, ()>
{ panic!("STUB: not implemented") }

fn parse_radix(chars: &[char], index: usize) -> (usize, usize)
{ panic!("STUB: not implemented") }