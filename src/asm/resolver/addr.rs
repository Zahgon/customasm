use crate::*;

pub fn resolve_addr(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    fileserver: &mut dyn util::FileServer,
    ast_addr: &asm::AstDirectiveAddr,
    decls: &asm::ItemDecls,
    defs: &mut asm::ItemDefs,
    ctx: &asm::ResolverContext)
    -> Result<asm::ResolutionState, ()>
{ panic!("STUB: not implemented") }

pub fn finalize_addr(
    report: &mut diagn::Report,
    ast_addr: &asm::AstDirectiveAddr,
    defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext)
    -> Result<usize, ()>
{ panic!("STUB: not implemented") }