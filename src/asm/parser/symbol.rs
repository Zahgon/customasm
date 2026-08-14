use crate::*;

#[derive(Clone, Debug)]
pub struct AstSymbol
{
    pub decl_span: diagn::Span,
    pub hierarchy_level: usize,
    pub name: String,
    pub kind: AstSymbolKind,
    pub no_emit: bool,
    
    pub item_ref: Option<util::ItemRef::<asm::Symbol>>,
}

#[derive(Clone, Debug)]
pub enum AstSymbolKind
{
    Constant(AstSymbolConstant),
    Label,
}

#[derive(Clone, Debug)]
pub struct AstSymbolConstant
{
    pub expr: expr::Expr,
}

pub fn parse(
    report: &mut diagn::Report,
    walker: &mut syntax::Walker)
    -> Result<asm::AstAny, ()>
{ panic!("STUB: not implemented") }