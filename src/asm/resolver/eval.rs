use crate::*;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum AsmBuiltinSymbol
{
    ProgramCounter,
}

pub fn eval(
    report: &mut diagn::Report,
    fileserver: &mut dyn util::FileServer,
    opts: &asm::AssemblyOptions,
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext,
    eval_ctx: &mut expr::EvalContext,
    expr: &expr::Expr)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn eval_simple(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    expr: &expr::Expr)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn eval_certain(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    expr: &expr::Expr)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn eval_ctxlabel(
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext,
    query: &mut expr::EvalCtxLabelQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn eval_variable(
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext,
    query: &mut expr::EvalVariableQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn eval_variable_simple(
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    query: &mut expr::EvalVariableQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn eval_variable_certain(
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    query: &mut expr::EvalVariableQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn resolve_builtin_symbol(
    name: &str,
    opts: &asm::AssemblyOptions)
    -> Option<AsmBuiltinSymbol>
{ panic!("STUB: not implemented") }

fn eval_builtin_symbol(
    _decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext,
    query: &mut expr::EvalVariableQuery,
    name: &str)
    -> Result<Option<expr::Value>, ()>
{ panic!("STUB: not implemented") }

pub fn eval_member(
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    _ctx: Option<&asm::ResolverContext>,
    query: &mut expr::EvalMemberQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn eval_member_bankdef(
    _decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    _ctx: Option<&asm::ResolverContext>,
    query: &mut expr::EvalMemberQuery)
    -> Result<Option<expr::Value>, ()>
{ panic!("STUB: not implemented") }