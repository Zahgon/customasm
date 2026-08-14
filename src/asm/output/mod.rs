use crate::*;

pub fn check_bank_overlap(
    report: &mut diagn::Report,
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs)
    -> Result<(), ()>
{ panic!("STUB: not implemented") }

pub fn build_output(
    report: &mut diagn::Report,
    ast: &asm::AstTopLevel,
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs)
    -> Result<util::BitVec, ()>
{ panic!("STUB: not implemented") }

fn fill_banks(
    defs: &asm::ItemDefs,
    output: &mut util::BitVec)
{ panic!("STUB: not implemented") }

fn check_bank_usage(
    report: &mut diagn::Report,
    span: diagn::Span,
    defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext)
    -> Result<(), ()>
{ panic!("STUB: not implemented") }

fn check_bank_output(
    report: &mut diagn::Report,
    span: diagn::Span,
    decls: &asm::ItemDecls,
    defs: &asm::ItemDefs,
    ctx: &asm::ResolverContext,
    size: usize,
    write: bool)
    -> Result<(), ()>
{ panic!("STUB: not implemented") }