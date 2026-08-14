use crate::*;

#[derive(Clone, Debug)]
pub struct AstDirectiveData
{
    pub header_span: diagn::Span,
    pub elem_size: Option<usize>,
    pub elems: Vec<expr::Expr>,

    pub item_refs: Vec<util::ItemRef<asm::DataElement>>,
}

pub fn parse(
    report: &mut diagn::Report,
    walker: &mut syntax::Walker,
    elem_size: Option<usize>,
    header_span: diagn::Span)
    -> Result<AstDirectiveData, ()>
{ panic!("STUB: not implemented") }