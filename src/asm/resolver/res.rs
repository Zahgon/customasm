use crate::*;

pub fn resolve_res(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    fileserver: &mut dyn util::FileServer,
    ast_res: &asm::AstDirectiveRes,
    decls: &asm::ItemDecls,
    defs: &mut asm::ItemDefs,
    ctx: &asm::ResolverContext)
    -> Result<asm::ResolutionState, ()>
{ panic!("STUB: not implemented") }

pub fn finalize_res(
    report: &mut diagn::Report,
    ast_res: &asm::AstDirectiveRes,
    defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext)
    -> Result<usize, ()>
{ panic!("STUB: not implemented") }