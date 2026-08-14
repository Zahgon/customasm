use crate::*;

#[derive(Debug)]
pub struct AddrDirective
{
    pub item_ref: util::ItemRef<Self>,
    pub value: expr::Value,
    pub offset_from_bank_start_in_bits: usize,
    pub resolved: bool,
}

pub fn define(
    _report: &mut diagn::Report,
    ast: &mut asm::AstTopLevel,
    _decls: &mut asm::ItemDecls,
    defs: &mut asm::ItemDefs)
    -> Result<(), ()>
{ panic!("STUB: not implemented") }