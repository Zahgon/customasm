use crate::*;

#[derive(Clone, Debug)]
pub struct AstDirectiveNoEmit
{
    pub header_span: diagn::Span,
    pub status: bool,
}

pub fn parse(
    report: &mut diagn::Report,
    _walker: &mut syntax::Walker,
    header_span: diagn::Span)
    -> Result<AstDirectiveNoEmit, ()>
{ panic!("STUB: not implemented") }