use crate::*;

#[derive(Clone, Debug)]
pub struct AstDirectiveBank
{
    pub header_span: diagn::Span,
    pub name_span: diagn::Span,
    pub name: String,
    
    pub item_ref: Option<util::ItemRef::<asm::Bankdef>>,
}

pub fn parse(
    report: &mut diagn::Report,
    walker: &mut syntax::Walker,
    header_span: diagn::Span)
    -> Result<AstDirectiveBank, ()>
{ panic!("STUB: not implemented") }