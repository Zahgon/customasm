use crate::*;

#[derive(Clone, Debug)]
pub struct AstDirectiveIf
{
    pub header_span: diagn::Span,
    pub condition_expr: expr::Expr,

    pub true_arm: asm::AstTopLevel,
    pub false_arm: Option<asm::AstTopLevel>,
}

pub fn parse(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    walker: &mut syntax::Walker,
    header_span: diagn::Span)
    -> Result<AstDirectiveIf, ()>
{ panic!("STUB: not implemented") }

fn parse_braced_block(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    walker: &mut syntax::Walker)
    -> Result<asm::AstTopLevel, ()>
{ panic!("STUB: not implemented") }

fn parse_else_blocks(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    walker: &mut syntax::Walker)
    -> Result<Option<asm::AstTopLevel>, ()>
{ panic!("STUB: not implemented") }