use crate::*;

pub fn resolve_ifs(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    fileserver: &mut dyn util::FileServer,
    ast: &mut asm::AstTopLevel,
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs)
    -> Result<usize, ()>
{ panic!("STUB: not implemented") }

pub fn check_leftover_ifs(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    ast: &asm::AstTopLevel,
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs)
    -> Result<(), ()>
{ panic!("STUB: not implemented") }