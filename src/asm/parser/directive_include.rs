use crate::*;

#[derive(Clone, Debug)]
pub struct AstDirectiveInclude
{
    pub header_span: diagn::Span,
    pub filename_span: diagn::Span,
    pub filename: String,
}

pub fn parse(
    report: &mut diagn::Report,
    walker: &mut syntax::Walker,
    header_span: diagn::Span)
    -> Result<AstDirectiveInclude, ()>
{ panic!("STUB: not implemented") }