use crate::*;

struct AsmBlockLabel
{
    pub name: String,
    pub value: expr::Value,
}

struct AsmBlockInstruction<'opts>
{
    pub src: String,
    pub substs: Vec<AsmSubstitution>,
    pub eval_ctx: expr::EvalContext<'opts>,
    pub matches: asm::InstructionMatches,
    pub encoding: expr::Value,
    pub resolved: bool,
}

pub fn eval_asm(
    fileserver: &mut dyn util::FileServer,
    opts: &asm::AssemblyOptions,
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext,
    query: &mut expr::EvalAsmBlockQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

fn resolve_iteratively(
    fileserver: &mut dyn util::FileServer,
    opts: &asm::AssemblyOptions,
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext,
    query: &mut expr::EvalAsmBlockQuery,
    position_at_start: usize,
    position_at_start_resolved: bool,
    labels: &mut Vec<AsmBlockLabel>,
    instrs: &mut Vec<AsmBlockInstruction>)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

struct AsmBlockResult
{
    value: expr::Value,
    resolution: asm::ResolutionState,
}

fn resolve_once(
    fileserver: &mut dyn util::FileServer,
    _opts: &asm::AssemblyOptions,
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext,
    query: &mut expr::EvalAsmBlockQuery,
    position_at_start: usize,
    position_at_start_resolved: bool,
    labels: &mut Vec<AsmBlockLabel>,
    instrs: &mut Vec<AsmBlockInstruction>,
    is_first_iteration: bool,
    is_last_iteration: bool)
    -> Result<AsmBlockResult, ()>
{ panic!("STUB: not implemented") }

struct AsmSubstitution
{
    pub start: usize,
    pub end: usize,
    pub name: String,
    pub span: diagn::Span,
}

fn parse_substitutions<'excerpt>(
    report: &mut diagn::Report,
    span: diagn::Span,
    excerpt: &'excerpt str)
    -> Result<Vec<AsmSubstitution>, ()>
{ panic!("STUB: not implemented") }

fn perform_substitutions<'src, 'opts>(
    excerpt: &'src str,
    substs: &Vec<AsmSubstitution>,
    new_eval_ctx: &mut expr::EvalContext<'opts>,
    info: &mut expr::EvalAsmBlockQuery)
    -> Result<String, ()>
{ panic!("STUB: not implemented") }
