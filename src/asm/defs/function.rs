use crate::*;

#[derive(Debug)]
pub struct Function
{
    pub item_ref: util::ItemRef<asm::Symbol>,
    pub fn_ref: util::ItemRef<Self>,
    pub params: Vec<FunctionParameter>,
    pub body: expr::Expr,
}

#[derive(Debug)]
pub struct FunctionParameter
{
    pub name: String,
}

pub fn define(
    _report: &mut diagn::Report,
    ast: &asm::AstTopLevel,
    _decls: &mut asm::ItemDecls,
    defs: &mut asm::ItemDefs)
    -> Result<(), ()>
{ panic!("STUB: not implemented") }