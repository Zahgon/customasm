use crate::*;

pub fn resolve_data_element(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    fileserver: &mut dyn util::FileServer,
    ast_data: &asm::AstDirectiveData,
    elem_index: usize,
    decls: &asm::ItemDecls,
    defs: &mut asm::ItemDefs,
    ctx: &asm::ResolverContext)
    -> Result<asm::ResolutionState, ()>
{ panic!("STUB: not implemented") }

pub fn check_final_data_element(
    report: &mut diagn::Report,
    span: diagn::Span,
    elem: &asm::DataElement)
    -> Result<util::BigInt, ()>
{ panic!("STUB: not implemented") }