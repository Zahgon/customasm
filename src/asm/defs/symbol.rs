use crate::*;

#[derive(Debug)]
pub struct Symbol
{
    pub item_ref: util::ItemRef<Self>,
    pub no_emit: bool,
    pub value: expr::Value,
    pub resolved: bool,
    pub driver_defined: bool,
    pub bankdef_ref: Option<util::ItemRef<asm::Bankdef>>,
}

pub fn define(
    _report: &mut diagn::Report,
    _opts: &asm::AssemblyOptions,
    ast: &asm::AstTopLevel,
    _decls: &asm::ItemDecls,
    defs: &mut asm::ItemDefs)
    -> Result<(), ()>
{ panic!("STUB: not implemented") }