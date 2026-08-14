use crate::*;

#[derive(Debug)]
pub struct Ruledef
{
    pub item_ref: util::ItemRef<Self>,
    pub is_subruledef: bool,
    pub rules: Vec<Rule>,
}

#[derive(Debug)]
pub struct Rule
{
    pub pattern_span: diagn::Span,
    pub pattern: RulePattern,

    pub exact_part_count: usize,
    
    pub parameters: Vec<RuleParameter>,
    pub expr: expr::Expr,
}

pub type RulePattern = Vec<RulePatternPart>;

#[derive(Debug)]
pub enum RulePatternPart
{
    Whitespace,
    Exact(char),
    ParameterIndex(usize),
}

#[derive(Debug)]
pub struct RuleParameter
{
    pub name: String,
    pub typ: RuleParameterType,
}

#[derive(Copy, Clone, Debug)]
pub enum RuleParameterType
{
    Unspecified,
    RuledefRef(util::ItemRef<Ruledef>),
    Unsigned(usize),
    Signed(usize),
    Integer(usize),
}

pub fn define(
    report: &mut diagn::Report,
    ast: &asm::AstTopLevel,
    decls: &mut asm::ItemDecls,
    defs: &mut asm::ItemDefs)
    -> Result<(), ()>
{ panic!("STUB: not implemented") }

pub fn resolve_rule(
    report: &mut diagn::Report,
    decls: &mut asm::ItemDecls,
    ast_rule: &asm::AstRule)
    -> Result<Rule, ()>
{ panic!("STUB: not implemented") }

pub fn resolve_rule_parameter(
    report: &mut diagn::Report,
    decls: &mut asm::ItemDecls,
    parameters: &mut Vec::<RuleParameter>,
    ast_param: &asm::AstRuleParameter)
    -> Result<usize, ()>
{ panic!("STUB: not implemented") }

impl Ruledef
{
    pub fn get_rule(&self, rule_ref: util::ItemRef<Rule>) -> &Rule
    { panic!("STUB: not implemented") }

    pub fn iter_rule_refs(&self) -> impl Iterator<Item = util::ItemRef<Rule>>
    {
        (0..self.rules.len())
            .into_iter()
            .map(|i| util::ItemRef::<Rule>::new(i))
    }
}