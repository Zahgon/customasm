use crate::*;

pub struct StaticallyKnownProvider<'a>
{
	pub opts: &'a asm::AssemblyOptions,
	pub locals: std::collections::HashMap<String, StaticallyKnownLocal>,
}

impl<'a> StaticallyKnownProvider<'a>
{
	pub fn new(opts: &'a asm::AssemblyOptions) -> StaticallyKnownProvider<'a>
	{ panic!("STUB: not implemented") }
}

pub struct StaticallyKnownLocal
{
	pub size: Option<usize>,
	pub value_known: bool,
}

impl StaticallyKnownLocal
{
	pub fn new() -> StaticallyKnownLocal
	{ panic!("STUB: not implemented") }
}

impl expr::Expr
{
	pub fn size_guess(
		&self,
		provider: &StaticallyKnownProvider)
		-> Option<usize>
	{ panic!("STUB: not implemented") }
}