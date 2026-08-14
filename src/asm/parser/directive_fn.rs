use crate::*;

#[derive(Clone, Debug)]
pub struct AstDirectiveFn
{
    pub header_span: diagn::Span,
    pub name_span: diagn::Span,
    pub name: String,
    pub params: Vec<AstFnParameter>,
    pub body: expr::Expr,

    pub item_ref: Option<util::ItemRef<asm::Symbol>>,
}

#[derive(Clone, Debug)]
pub struct AstFnParameter
{
    pub name: String,
}

pub fn parse(
    report: &mut diagn::Report,
    walker: &mut syntax::Walker,
    header_span: diagn::Span)
    -> Result<AstDirectiveFn, ()>
{ panic!("STUB: not implemented") }