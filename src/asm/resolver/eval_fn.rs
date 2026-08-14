use crate::*;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum AsmBuiltinFn
{
    Incbin,
    Incbinstr,
    Inchexstr,
    Bankof,
}

type AsmBuiltinFnEval = fn(
    fileserver: &mut dyn util::FileServer,
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext,
    query: &mut expr::EvalFunctionQuery)
    -> Result<expr::Value, ()>;

pub fn resolve_builtin_fn(
    name: &str,
    opts: &asm::AssemblyOptions)
    -> Option<AsmBuiltinFn>
{ panic!("STUB: not implemented") }

pub fn get_builtin_fn_eval(
    builtin_fn: AsmBuiltinFn)
    -> AsmBuiltinFnEval
{ panic!("STUB: not implemented") }

pub fn eval_fn(
    fileserver: &mut dyn util::FileServer,
    opts: &asm::AssemblyOptions,
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext,
    query: &mut expr::EvalFunctionQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

fn eval_builtin_incbin(
    fileserver: &mut dyn util::FileServer,
    _decls: &asm::ItemDecls,
    _defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext,
    query: &mut expr::EvalFunctionQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

fn eval_builtin_incbinstr(
    fileserver: &mut dyn util::FileServer,
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext,
    query: &mut expr::EvalFunctionQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

fn eval_builtin_inchexstr(
    fileserver: &mut dyn util::FileServer,
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext,
    query: &mut expr::EvalFunctionQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

fn eval_builtin_incstr(
    fileserver: &mut dyn util::FileServer,
    bits_per_char: usize,
    _decls: &asm::ItemDecls,
    _defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext,
    query: &mut expr::EvalFunctionQuery,
    funcname: &str)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

fn eval_builtin_bankof(
    _fileserver: &mut dyn util::FileServer,
    decls: &asm::ItemDecls,
    _defs: &asm::ItemDefs,
    _ctx: &asm::ResolverContext,
    query: &mut expr::EvalFunctionQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }