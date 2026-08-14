use crate::*;

pub fn resolve_constants_simple(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    _fileserver: &mut dyn util::FileServer,
    ast: &asm::AstTopLevel,
    decls: &asm::ItemDecls,
    defs: &mut asm::ItemDefs)
    -> Result<usize, ()>
{ panic!("STUB: not implemented") }

fn resolve_constant_simple(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    ast_symbol: &asm::AstSymbol,
    decls: &asm::ItemDecls,
    defs: &mut asm::ItemDefs)
    -> Result<asm::ResolutionState, ()>
{ panic!("STUB: not implemented") }

pub fn resolve_constant(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    fileserver: &mut dyn util::FileServer,
    ast_symbol: &asm::AstSymbol,
    decls: &asm::ItemDecls,
    defs: &mut asm::ItemDefs,
    ctx: &asm::ResolverContext)
    -> Result<asm::ResolutionState, ()>
{ panic!("STUB: not implemented") }