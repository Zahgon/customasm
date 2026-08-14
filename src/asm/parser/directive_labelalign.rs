use crate::*;

#[derive(Clone, Debug)]
pub struct AstDirectiveLabelAlign
{
    pub header_span: diagn::Span,
    pub expr: expr::Expr,
}

pub fn parse(
    report: &mut diagn::Report,
    _walker: &mut syntax::Walker,
    header_span: diagn::Span)
    -> Result<AstDirectiveLabelAlign, ()>
{ panic!("STUB: not implemented") }