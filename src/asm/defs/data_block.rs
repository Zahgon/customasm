use crate::*;

#[derive(Debug)]
pub struct DataElement
{
    pub item_ref: util::ItemRef<Self>,
    pub elem_size: Option<usize>,
    pub encoding: expr::Value,
    pub resolved: bool,
}

pub fn define(
    _report: &mut diagn::Report,
    _opts: &asm::AssemblyOptions,
    ast: &mut asm::AstTopLevel,
    _decls: &mut asm::ItemDecls,
    defs: &mut asm::ItemDefs)
    -> Result<(), ()>
{ panic!("STUB: not implemented") }