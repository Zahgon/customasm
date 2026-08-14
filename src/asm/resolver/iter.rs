use crate::*;

pub struct ResolveIterator<'ast, 'decls>
{
    ast: &'ast asm::AstTopLevel,

    index: usize,

    subindex: usize,

    index_prev: Option<usize>,

    subindex_prev: Option<usize>,

    is_first_iteration: bool,
    is_last_iteration: bool,
    symbol_ctx: &'decls util::SymbolContext,
    bank_ref: util::ItemRef<asm::Bankdef>,
    bank_data: Vec<BankData>,
}

#[derive(Copy, Clone, Debug)]
pub struct BankData
{
    pub cur_position: usize,
    pub cur_position_resolved: bool,
}

#[derive(Clone)]
pub enum ResolverNode<'ast>
{
    None,
    Symbol(&'ast asm::AstSymbol),
    Instruction(&'ast asm::AstInstruction),
    DataElement(&'ast asm::AstDirectiveData, usize),
    Res(&'ast asm::AstDirectiveRes),
    Align(&'ast asm::AstDirectiveAlign),
    Addr(&'ast asm::AstDirectiveAddr),
    Assert(&'ast asm::AstDirectiveAssert),
}

#[derive(Clone)]
pub struct ResolverContext<'iter, 'ast, 'decls>
{
    pub node: ResolverNode<'ast>,
    pub is_first_iteration: bool,
    pub is_last_iteration: bool,
    pub file_handle_ctx: Option<util::FileServerHandle>,
    pub symbol_ctx: &'decls util::SymbolContext,
    pub bank_ref: util::ItemRef<asm::Bankdef>,
    pub bank_data: &'iter BankData,
}

impl<'ast, 'decls> ResolveIterator<'ast, 'decls>
{
    pub fn new<'defs>(
        ast: &'ast asm::AstTopLevel,
        defs: &'defs asm::ItemDefs,
        is_first_iteration: bool,
        is_last_iteration: bool)
        -> ResolveIterator<'ast, 'decls>
    { panic!("STUB: not implemented") }

    pub fn next<'iter>(
        &'iter mut self,
        report: &mut diagn::Report,
        decls: &'decls asm::ItemDecls,
        defs: &asm::ItemDefs)
        -> Result<Option<ResolverContext<'iter, 'ast, 'decls>>, ()>
    { panic!("STUB: not implemented") }

    pub fn next_simple<'iter>(
        &'iter mut self,
        _report: &mut diagn::Report,
        decls: &'decls asm::ItemDecls,
        _defs: &asm::ItemDefs)
        -> Result<Option<ResolverContext<'iter, 'ast, 'decls>>, ()>
    { panic!("STUB: not implemented") }

    fn advance_address(
        &mut self,
        report: &mut diagn::Report,
        defs: &asm::ItemDefs)
        -> Result<(), ()>
    { panic!("STUB: not implemented") }
}

fn bits_until_alignment(
    report: &mut diagn::Report,
    span: diagn::Span,
    cur_address_in_bits: util::BigInt,
    alignment: usize)
    -> Result<usize, ()>
{ panic!("STUB: not implemented") }

impl<'iter, 'ast, 'decls> ResolverContext<'iter, 'ast, 'decls>
{
    pub fn can_guess(&self) -> bool
    { panic!("STUB: not implemented") }

    pub fn get_output_position(
        &self,
        defs: &asm::ItemDefs)
        -> Option<usize>
    { panic!("STUB: not implemented") }

    pub fn get_address(
        &self,
        report: &mut diagn::Report,
        span: diagn::Span,
        defs: &asm::ItemDefs,
        can_guess: bool)
        -> Result<Option<util::BigInt>, ()>
    { panic!("STUB: not implemented") }

    pub fn eval_address(
        &self,
        report: &mut diagn::Report,
        span: diagn::Span,
        defs: &asm::ItemDefs,
        can_guess: bool)
        -> Result<expr::Value, ()>
    { panic!("STUB: not implemented") }
}