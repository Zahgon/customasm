use crate::*;

#[derive(Clone, Debug)]
pub struct AstDirectiveBits
{
    pub header_span: diagn::Span,
    pub expr: expr::Expr,
}

pub fn parse(
    report: &mut diagn::Report,
    _walker: &mut syntax::Walker,
    header_span: diagn::Span)
    -> Result<AstDirectiveBits, ()>
{ panic!("STUB: not implemented") }