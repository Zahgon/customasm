use crate::*;

#[derive(Clone, Debug)]
pub struct AstDirectiveRes
{
    pub header_span: diagn::Span,
    pub expr: expr::Expr,

    pub item_ref: Option<util::ItemRef<asm::ResDirective>>,
}

pub fn parse(
    report: &mut diagn::Report,
    walker: &mut syntax::Walker,
    header_span: diagn::Span)
    -> Result<AstDirectiveRes, ()>
{ panic!("STUB: not implemented") }