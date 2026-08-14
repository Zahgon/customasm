use crate::*;

#[derive(Copy, Clone, Hash, Eq)]
pub struct Span
{
	pub file_handle: util::FileServerHandle,

	location: (usize, usize),
}

impl Span
{
	pub fn new(
		file_handle: util::FileServerHandle,
		start: usize,
		end: usize)
		-> Span
	{ panic!("STUB: not implemented") }
	
	pub fn new_dummy() -> Span
	{ panic!("STUB: not implemented") }

	pub fn location(&self) -> Option<(usize, usize)>
	{ panic!("STUB: not implemented") }

	pub fn length(&self) -> usize
	{ panic!("STUB: not implemented") }
	
	pub fn before(&self) -> Span
	{ panic!("STUB: not implemented") }
	
	pub fn after(&self) -> Span
	{ panic!("STUB: not implemented") }
	
	pub fn join(&self, other: Span) -> Span
	{ panic!("STUB: not implemented") }
}

impl PartialEq for Span
{
	fn eq(&self, other: &diagn::Span) -> bool
	{ panic!("STUB: not implemented") }
}

impl std::fmt::Debug for Span
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
    { panic!("STUB: not implemented") }
}