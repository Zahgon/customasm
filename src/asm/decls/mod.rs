use crate::*;

mod bank;
mod bankdef;
mod ruledef;
mod symbol;
mod function;

#[derive(Debug)]
pub struct ItemDecls
{
    pub bankdefs: util::SymbolManager<asm::Bankdef>,
    pub ruledefs: util::SymbolManager<asm::Ruledef>,
    pub symbols: util::SymbolManager<asm::Symbol>,
}

pub fn init(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions)
    -> Result<ItemDecls, ()>
{ panic!("STUB: not implemented") }

pub fn collect(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    ast: &mut asm::AstTopLevel,
    decls: &mut asm::ItemDecls)
    -> Result<(), ()>
{ panic!("STUB: not implemented") }