use crate::*;

#[derive(Debug)]
pub struct ResDirective
{
    pub item_ref: util::ItemRef<Self>,
    pub value: expr::Value,
    pub reserve_size: usize,
    pub resolved: bool,
}

pub fn define(
    _report: &mut diagn::Report,
    ast: &mut asm::AstTopLevel,
    _decls: &mut asm::ItemDecls,
    defs: &mut asm::ItemDefs)
    -> Result<(), ()>
{ panic!("STUB: not implemented") }