use crate::*;

pub struct AstFields
{
    span: diagn::Span,
    fields: Vec<AstField>,
}

#[derive(Debug)]
pub struct AstField
{
    pub span: diagn::Span,
    pub name: String,
    pub maybe_expr: Option<expr::Expr>,
}

pub fn parse(
    report: &mut diagn::Report,
    walker: &mut syntax::Walker)
    -> Result<AstFields, ()>
{ panic!("STUB: not implemented") }

impl AstFields
{
    pub fn extract_optional(
        &mut self,
        field_name: &str)
        -> Option<AstField>
    { panic!("STUB: not implemented") }

    pub fn extract(
        &mut self,
        report: &mut diagn::Report,
        field_name: &str)
        -> Result<AstField, ()>
    { panic!("STUB: not implemented") }

    pub fn extract_as_expr(
        &mut self,
        report: &mut diagn::Report,
        field_name: &str)
        -> Result<Option<expr::Expr>, ()>
    { panic!("STUB: not implemented") }

    pub fn extract_as_optional_expr(
        &mut self,
        _report: &mut diagn::Report,
        field_name: &str)
        -> Result<Option<expr::Expr>, ()>
    { panic!("STUB: not implemented") }

    pub fn extract_as_bool(
        &mut self,
        _report: &mut diagn::Report,
        field_name: &str)
        -> Result<bool, ()>
    { panic!("STUB: not implemented") }

    pub fn report_remaining(
        &self,
        report: &mut diagn::Report)
        -> Result<(), ()>
    { panic!("STUB: not implemented") }
}