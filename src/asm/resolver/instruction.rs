use crate::*;

pub fn resolve_instruction(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    fileserver: &mut dyn util::FileServer,
    ast_instr: &asm::AstInstruction,
    decls: &asm::ItemDecls,
    defs: &mut asm::ItemDefs,
    ctx: &asm::ResolverContext)
    -> Result<asm::ResolutionState, ()>
{ panic!("STUB: not implemented") }

pub fn resolve_instruction_inner(
    report: &mut diagn::Report,
    span: diagn::Span,
    opts: &asm::AssemblyOptions,
    fileserver: &mut dyn util::FileServer,
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    src: &str,
    matches: &mut Vec<asm::InstructionMatch>,
    prev_encoding: &expr::Value,
    new_encoding: &mut expr::Value,
    is_resolved: &mut bool,
    suppress_diagn: bool,
    ctx: &asm::ResolverContext,
    arg_eval_ctx: &mut expr::EvalContext)
    -> Result<asm::ResolutionState, ()>
{ panic!("STUB: not implemented") }

pub fn finalize_instruction<'instr>(
    _report: &mut diagn::Report,
    _span: diagn::Span,
    instr: &'instr asm::Instruction)
    -> Result<&'instr util::BigInt, ()>
{ panic!("STUB: not implemented") }

pub fn resolve_encoding<'encoding>(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    instr_span: diagn::Span,
    fileserver: &mut dyn util::FileServer,
    matches: &'encoding mut asm::InstructionMatches,
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext,
    arg_eval_ctx: &mut expr::EvalContext)
    -> Result<Option<Vec<(usize, &'encoding expr::Value)>>, ()>
{ panic!("STUB: not implemented") }

fn resolve_instruction_matches(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    fileserver: &mut dyn util::FileServer,
    matches: &mut asm::InstructionMatches,
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext,
    arg_eval_ctx: &mut expr::EvalContext)
    -> Result<(), ()>
{ panic!("STUB: not implemented") }

fn build_recursive_candidate_note(
    depth: usize,
    instr_match: &asm::InstructionMatch,
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs)
    -> diagn::Message
{ panic!("STUB: not implemented") }

fn resolve_instruction_match(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    mtch: &asm::InstructionMatch,
    fileserver: &mut dyn util::FileServer,
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext,
    arg_eval_ctx: &mut expr::EvalContext)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

fn resolve_instruction_match_inner(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    mtch: &asm::InstructionMatch,
    fileserver: &mut dyn util::FileServer,
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext,
    arg_eval_ctx: &mut expr::EvalContext)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn check_and_constrain_argument(
    report: &mut diagn::Report,
    span: diagn::Span,
    value: expr::Value,
    typ: asm::RuleParameterType)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

fn check_and_constrain_value_for_integer_type(
    report: &mut diagn::Report,
    span: diagn::Span,
    size: usize,
    typename_prefix: &'static str,
    mut value: expr::Value,
    failure_check: impl Fn(&util::BigInt) -> bool)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }