use crate::*;

#[derive(Clone, Debug)]
pub struct AstDirectiveBankdef
{
    pub header_span: diagn::Span,
    pub name_span: diagn::Span,
    pub name: String,

    pub addr_unit: Option<expr::Expr>,
    pub label_align: Option<expr::Expr>,
	pub addr_start: Option<expr::Expr>,
	pub addr_end: Option<expr::Expr>,
	pub addr_size: Option<expr::Expr>,
	pub output_offset: Option<expr::Expr>,
	pub fill: bool,
	pub userdata: Option<expr::Expr>,
    
    pub item_ref: Option<util::ItemRef::<asm::Bankdef>>,
}

pub fn parse(
    report: &mut diagn::Report,
    walker: &mut syntax::Walker,
    header_span: diagn::Span)
    -> Result<AstDirectiveBankdef, ()>
{ panic!("STUB: not implemented") }