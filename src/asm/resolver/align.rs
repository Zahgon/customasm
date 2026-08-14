use crate::*;

pub fn resolve_align(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    fileserver: &mut dyn util::FileServer,
    ast_align: &asm::AstDirectiveAlign,
    decls: &asm::ItemDecls,
    defs: &mut asm::ItemDefs,
    ctx: &asm::ResolverContext)
    -> Result<asm::ResolutionState, ()>
{ panic!("STUB: not implemented") }

pub fn finalize_align(
    report: &mut diagn::Report,
    ast_align: &asm::AstDirectiveAlign,
    defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext)
    -> Result<usize, ()>
{ panic!("STUB: not implemented") }