use crate::*;

#[derive(Clone, Debug)]
pub struct AstInstruction
{
    pub span: diagn::Span,
    pub src: String,

    pub item_ref: Option<util::ItemRef<asm::Instruction>>,
}

pub fn parse(
    report: &mut diagn::Report,
    walker: &mut syntax::Walker)
    -> Result<AstInstruction, ()>
{ panic!("STUB: not implemented") }