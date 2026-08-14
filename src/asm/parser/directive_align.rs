use crate::*;

#[derive(Clone, Debug)]
pub struct AstDirectiveAlign
{
    pub header_span: diagn::Span,
    pub expr: expr::Expr,

    pub item_ref: Option<util::ItemRef<asm::AlignDirective>>,
}

pub fn parse(
    report: &mut diagn::Report,
    walker: &mut syntax::Walker,
    header_span: diagn::Span)
    -> Result<AstDirectiveAlign, ()>
{ panic!("STUB: not implemented") }