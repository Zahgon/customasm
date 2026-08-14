use crate::*;

#[derive(Debug)]
pub struct AlignDirective
{
    pub item_ref: util::ItemRef<Self>,
    pub align_size: usize,
    pub value: expr::Value,
    pub resolved: bool,
}

pub fn define(
    _report: &mut diagn::Report,
    ast: &mut asm::AstTopLevel,
    _decls: &mut asm::ItemDecls,
    defs: &mut asm::ItemDefs)
    -> Result<(), ()>
{ panic!("STUB: not implemented") }