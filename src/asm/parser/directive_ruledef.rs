use crate::*;

#[derive(Clone, Debug)]
pub struct AstDirectiveRuledef
{
    pub header_span: diagn::Span,
    pub name_span: diagn::Span,
    pub is_subruledef: bool,
    pub name: Option<String>,
    pub rules: Vec<AstRule>,

    pub item_ref: Option<util::ItemRef::<asm::Ruledef>>,
}

#[derive(Clone, Debug)]
pub struct AstRule
{
    pub pattern_span: diagn::Span,
    pub pattern: Vec<AstRulePatternPart>,
    pub expr: expr::Expr,
}

#[derive(Clone, Debug)]
pub enum AstRulePatternPart
{
    Whitespace,
    Exact(char),
    Parameter(AstRuleParameter),
}

#[derive(Clone, Debug)]
pub struct AstRuleParameter
{
    pub name_span: diagn::Span,
    pub type_span: diagn::Span,
    pub name: String,
    pub typ: AstRuleParameterType,
}

#[derive(Clone, Debug)]
pub enum AstRuleParameterType
{
    Unspecified,
    Ruledef(String),
    Unsigned(usize),
    Signed(usize),
    Integer(usize),
}

pub fn parse(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    walker: &mut syntax::Walker,
    is_subruledef: bool,
    header_span: diagn::Span)
    -> Result<AstDirectiveRuledef, ()>
{ panic!("STUB: not implemented") }

fn parse_rule(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    walker: &mut syntax::Walker,
    is_subruledef: bool)
    -> Result<AstRule, ()>
{ panic!("STUB: not implemented") }

fn parse_rule_parameter(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    walker: &mut syntax::Walker)
    -> Result<AstRuleParameter, ()>
{ panic!("STUB: not implemented") }

fn interpret_typename(
    typename: &str)
    -> AstRuleParameterType
{ panic!("STUB: not implemented") }