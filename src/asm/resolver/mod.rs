use crate::*;

mod iter;
pub use iter::{
    ResolveIterator,
    ResolverContext,
    ResolverNode,
    BankData,
};

mod constant;
pub use constant::{
    resolve_constants_simple,
    resolve_constant,
};

mod label;
mod instruction;
pub use instruction::{
    finalize_instruction,
};

mod data_block;
pub use data_block::{
    check_final_data_element,
};

mod res;
mod align;
mod addr;
mod assert;

mod directive_if;
pub use directive_if::{
    resolve_ifs,
    check_leftover_ifs,
};

mod eval;
pub use eval::{
    eval,
    eval_simple,
    eval_certain,
    eval_ctxlabel,
    eval_variable,
    eval_variable_simple,
    eval_variable_certain,
    eval_member,
    resolve_builtin_symbol,
};

mod eval_asm;
pub use eval_asm::eval_asm;

mod eval_fn;
pub use eval_fn::{
    AsmBuiltinFn,
    resolve_builtin_fn,
    get_builtin_fn_eval,
    eval_fn,
};

#[derive(Copy, Clone)]
pub enum ResolutionState
{
    Unresolved,
    Stable,
    Resolved,
}

impl ResolutionState
{
    pub fn is_resolved(&self) -> bool
    { panic!("STUB: not implemented") }

    pub fn is_stable_or_resolved(&self) -> bool
    { panic!("STUB: not implemented") }

    pub fn merge(&mut self, other: ResolutionState)
    { panic!("STUB: not implemented") }

    pub fn debug_label(&self) -> &'static str
    { panic!("STUB: not implemented") }
}

pub fn resolve_iteratively(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    fileserver: &mut dyn util::FileServer,
    ast: &asm::AstTopLevel,
    decls: &asm::ItemDecls,
    defs: &mut asm::ItemDefs,
    max_iterations: usize)
    -> Result<usize, ()>
{ panic!("STUB: not implemented") }

pub fn resolve_once(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    fileserver: &mut dyn util::FileServer,
    ast: &asm::AstTopLevel,
    decls: &asm::ItemDecls,
    defs: &mut asm::ItemDefs,
    iteration_index: usize,
    is_first_iteration: bool,
    is_last_iteration: bool)
    -> Result<asm::ResolutionState, ()>
{ panic!("STUB: not implemented") }

pub fn handle_value_resolution(
    opts: &asm::AssemblyOptions,
    report: &mut diagn::Report,
    span: diagn::Span,
    can_guess: bool,
    is_guess: bool,
    is_stable: bool,
    is_resolved: &mut bool,
    suppress_diagn: bool,
    debug_element_type: &str,
    user_element_type: &str,
    element_name: Option<&str>,
    value: &expr::Value)
    -> Result<asm::ResolutionState, ()>
{ panic!("STUB: not implemented") }