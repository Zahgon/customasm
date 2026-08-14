use crate::*;

type WorkingMatches<'src> = Vec<WorkingMatch<'src>>;

type WorkingMatch<'src> =
    (InstructionMatch, syntax::Walker<'src>);

pub type InstructionMatches = Vec<InstructionMatch>;

#[derive(Clone, Debug)]
pub struct InstructionMatch
{
    pub ruledef_ref: util::ItemRef<asm::Ruledef>,
    pub rule_ref: util::ItemRef<asm::Rule>,
    pub args: Vec<InstructionArgument>,
    pub exact_part_count: usize,
    pub encoding: InstructionMatchResolution,
    pub encoding_size_guess: Option<usize>,
}

impl InstructionMatch
{
    pub fn is_same(&self, other: &InstructionMatch) -> bool
    { panic!("STUB: not implemented") }
}

#[derive(Clone, Debug)]
pub enum InstructionMatchResolution
{
    Unresolved,
    FailedConstraint(expr::ValueMetadata, diagn::Message),
    Resolved(expr::Value),
}

impl InstructionMatchResolution
{
    pub fn is_resolved(&self) -> bool
    { panic!("STUB: not implemented") }

    pub fn is_resolved_or_failed(&self) -> bool
    { panic!("STUB: not implemented") }

    pub fn unwrap_resolved(&self) -> &expr::Value
    { panic!("STUB: not implemented") }

    pub fn is_guess(&self) -> bool
    { panic!("STUB: not implemented") }
}

#[derive(Clone, Debug)]
pub struct InstructionArgument
{
    pub kind: InstructionArgumentKind,
    pub span: diagn::Span,
    pub excerpt: String,
}

impl InstructionArgument
{
    pub fn is_same(&self, other: &InstructionArgument) -> bool
    { panic!("STUB: not implemented") }
}

#[derive(Clone, Debug)]
pub enum InstructionArgumentKind
{
    Expr(expr::Expr),
    Nested(InstructionMatch),
}

pub fn match_all(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    ast: &asm::AstTopLevel,
    _decls: &asm::ItemDecls,
    defs: &mut asm::ItemDefs)
    -> Result<(), ()>
{ panic!("STUB: not implemented") }

pub fn error_on_no_matches(
    report: &mut diagn::Report,
    span: diagn::Span,
    matches: &InstructionMatches)
    -> Result<(), ()>
{ panic!("STUB: not implemented") }

pub fn match_instr(
    opts: &asm::AssemblyOptions,
    defs: &asm::ItemDefs,
    span: diagn::Span,
    src: &str)
    -> InstructionMatches
{ panic!("STUB: not implemented") }

fn match_with_ruledef_map<'src>(
    defs: &asm::ItemDefs,
    walker: syntax::Walker<'src>)
    -> WorkingMatches<'src>
{ panic!("STUB: not implemented") }

fn match_with_ruledef<'src>(
    defs: &asm::ItemDefs,
    ruledef_ref: util::ItemRef<asm::Ruledef>,
    walker: syntax::Walker<'src>,
    needs_consume_all_tokens: bool)
    -> WorkingMatches<'src>
{ panic!("STUB: not implemented") }

fn begin_match_with_rule<'src>(
    defs: &asm::ItemDefs,
    ruledef_ref: util::ItemRef<asm::Ruledef>,
    rule_ref: util::ItemRef<asm::Rule>,
    rule: &asm::Rule,
    walker: syntax::Walker<'src>,
    needs_consume_all_tokens: bool)
    -> WorkingMatches<'src>
{ panic!("STUB: not implemented") }

fn match_with_rule<'src>(
    defs: &asm::ItemDefs,
    rule: &asm::Rule,
    mut walker: syntax::Walker<'src>,
    needs_consume_all_tokens: bool,
    at_pattern_part: usize,
    match_so_far: &mut InstructionMatch)
    -> WorkingMatches<'src>
{ panic!("STUB: not implemented") }

fn match_with_expr<'src>(
    defs: &asm::ItemDefs,
    rule: &asm::Rule,
    walker: syntax::Walker<'src>,
    needs_consume_all_tokens: bool,
    at_pattern_part: usize,
    match_so_far: InstructionMatch)
    -> WorkingMatches<'src>
{ panic!("STUB: not implemented") }

fn match_with_nested_ruledef<'src>(
    defs: &asm::ItemDefs,
    nested_ruledef_ref: util::ItemRef<asm::Ruledef>,
    rule: &asm::Rule,
    walker: syntax::Walker<'src>,
    needs_consume_all_tokens: bool,
    at_pattern_part: usize,
    match_so_far: InstructionMatch)
    -> WorkingMatches<'src>
{ panic!("STUB: not implemented") }

fn parse_with_and_without_lookahead<'src, FnParse, T>(
    pattern: &asm::RulePattern,
    at_pattern_part: usize,
    walker: syntax::Walker<'src>,
    mut parse_fn: FnParse,
    )
    -> Vec<(T, syntax::Walker<'src>)>
    where FnParse: FnMut(syntax::Walker<'src>) -> Vec<(T, syntax::Walker<'src>)>
{ panic!("STUB: not implemented") }

fn remove_duplicates<'src, T, FnDup>(
    mut list: Vec<(T, syntax::Walker<'src>)>,
    mut is_duplicate_fn: FnDup)
    -> Vec<(T, syntax::Walker<'src>)>
    where FnDup: FnMut(&(T, syntax::Walker<'src>), &(T, syntax::Walker<'src>)) -> bool
{ panic!("STUB: not implemented") }

fn parse_with_lookahead<'src, FnParse, T>(
    pattern: &asm::RulePattern,
    at_pattern_part: usize,
    mut walker: syntax::Walker<'src>,
    parse_fn: FnParse)
    -> Vec<(T, syntax::Walker<'src>)>
    where FnParse: FnOnce(syntax::Walker<'src>) -> Vec<(T, syntax::Walker<'src>)>
{ panic!("STUB: not implemented") }

fn find_lookahead_char(
    pattern: &[asm::RulePatternPart],
    at_pattern_part: usize)
    -> Option<char>
{ panic!("STUB: not implemented") }

fn get_recursive_exact_part_count(
    defs: &asm::ItemDefs,
    instr_match: &InstructionMatch)
    -> usize
{ panic!("STUB: not implemented") }

fn get_encoding_size_guess(
    opts: &asm::AssemblyOptions,
    defs: &asm::ItemDefs,
    mtch: &asm::InstructionMatch)
    -> Option<usize>
{ panic!("STUB: not implemented") }