use crate::*;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ExprBuiltinFn
{
    Assert,
    Sizeof,
    Le,
    Ascii,
    Utf8,
    Utf16be,
    Utf16le,
    Utf32be,
    Utf32le,
    Strlen,
}

pub fn resolve_builtin_fn(
    name: &str,
    opts: &asm::AssemblyOptions)
    -> Option<ExprBuiltinFn>
{ panic!("STUB: not implemented") }

pub fn get_builtin_fn_eval(
    builtin_fn: ExprBuiltinFn)
    -> fn(&mut expr::EvalFunctionQuery) -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn get_builtin_fn_size_guess(
    builtin_fn: ExprBuiltinFn,
    provider: &expr::StaticallyKnownProvider,
    args: &Vec<expr::Expr>)
    -> Option<usize>
{ panic!("STUB: not implemented") }

pub fn eval_builtin_assert(
    query: &mut expr::EvalFunctionQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn eval_builtin_sizeof(
    query: &mut expr::EvalFunctionQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn eval_builtin_le(
    query: &mut expr::EvalFunctionQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn eval_builtin_string_encoding(
    encoding: &str,
    query: &mut expr::EvalFunctionQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn eval_builtin_ascii(
    query: &mut expr::EvalFunctionQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn eval_builtin_utf8(
    query: &mut expr::EvalFunctionQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn eval_builtin_utf16be(
    query: &mut expr::EvalFunctionQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn eval_builtin_utf16le(
    query: &mut expr::EvalFunctionQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn eval_builtin_utf32be(
    query: &mut expr::EvalFunctionQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn eval_builtin_utf32le(
    query: &mut expr::EvalFunctionQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn eval_builtin_strlen(
    query: &mut expr::EvalFunctionQuery)
    -> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }