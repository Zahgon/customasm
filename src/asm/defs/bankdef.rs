use crate::*;

#[derive(Debug)]
pub struct Bankdef
{
    pub item_ref: util::ItemRef<Self>,
    pub addr_unit: usize,
    pub label_align: Option<usize>,
	pub addr_start: util::BigInt,
    pub size_in_units: Option<usize>,
    pub size_in_bits: Option<usize>,
	pub output_offset: Option<usize>,
	pub fill: bool,
	pub userdata: expr::Value,
}

pub fn define(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    ast: &asm::AstTopLevel,
    decls: &mut asm::ItemDecls,
    defs: &mut asm::ItemDefs)
    -> Result<(), ()>
{ panic!("STUB: not implemented") }