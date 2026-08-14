use crate::*;

#[derive(Clone, Debug)]
pub struct AstDirectiveAddr
{
    pub header_span: diagn::Span,
    pub expr: expr::Expr,

    pub item_ref: Option<util::ItemRef<asm::AddrDirective>>,
}

pub fn parse(
    report: &mut diagn::Report,
    walker: &mut syntax::Walker,
    header_span: diagn::Span)
    -> Result<AstDirectiveAddr, ()>
{ panic!("STUB: not implemented") }