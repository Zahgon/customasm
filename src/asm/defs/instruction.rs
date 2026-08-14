use crate::*;

#[derive(Debug)]
pub struct Instruction
{
    pub matches: asm::InstructionMatches,
    pub encoding_size_guess: Option<usize>,
    pub encoding: expr::Value,
    pub resolved: bool,
}

pub fn define(
    _report: &mut diagn::Report,
    ast: &mut asm::AstTopLevel,
    _decls: &mut asm::ItemDecls,
    defs: &mut asm::ItemDefs)
    -> Result<(), ()>
{ panic!("STUB: not implemented") }