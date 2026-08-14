use crate::*;

#[derive(Debug)]
pub struct SymbolManager<T>
{
    decls: Vec<SymbolDecl<T>>,
    pub(super) globals: std::collections::HashMap<String, util::ItemRef<T>>,
    span_refs: std::collections::HashMap<diagn::Span, util::ItemRef<T>>,
    report_as: &'static str,
}

#[derive(Debug)]
pub struct SymbolDecl<T>
{
    pub span: diagn::Span,
    pub name: String,
    pub kind: SymbolKind,
    pub depth: usize,
    pub ctx: SymbolContext,
    pub bank_ref: Option<util::ItemRef<asm::Bankdef>>,
    pub item_ref: util::ItemRef<T>,
    pub(super) children: std::collections::HashMap<String, util::ItemRef<T>>,
}

#[derive(Copy, Clone, Debug)]
pub enum SymbolKind
{
    Constant,
    Label,
    Function,
    Other,
}

#[derive(Clone, Debug)]
pub struct SymbolContext
{
    hierarchy: Vec<String>,
}

impl SymbolContext
{
    pub fn get_hierarchy(&self) -> &[String]
    { panic!("STUB: not implemented") }
}

impl<T> SymbolManager<T>
{
    pub fn new(report_as: &'static str) -> SymbolManager<T>
    { panic!("STUB: not implemented") }

    pub fn traverse<S>(
        &self,
        parent_ref: Option<util::ItemRef<T>>,
        hierarchy: &[S])
        -> Option<util::ItemRef<T>>
        where S: std::borrow::Borrow<str>
    { panic!("STUB: not implemented") }

    fn get_parent<S>(
        &self,
        parent_ref: Option<util::ItemRef<T>>,
        hierarchy: &[S])
        -> Option<util::ItemRef<T>>
        where S: std::borrow::Borrow<str>
    { panic!("STUB: not implemented") }

    fn get_children(
        &self,
        parent_ref: Option<util::ItemRef<T>>)
        -> &std::collections::HashMap<String, util::ItemRef<T>>
    { panic!("STUB: not implemented") }

    fn get_children_mut(
        &mut self,
        parent_ref: Option<util::ItemRef<T>>)
        -> &mut std::collections::HashMap<String, util::ItemRef<T>>
    { panic!("STUB: not implemented") }

    pub fn get(
        &self,
        item_ref: util::ItemRef<T>)
        -> &util::SymbolDecl<T>
    { panic!("STUB: not implemented") }

    pub fn get_mut(
        &mut self,
        item_ref: util::ItemRef<T>)
        -> &mut util::SymbolDecl<T>
    { panic!("STUB: not implemented") }

    pub fn get_by_name_global(
        &self,
        report: &mut diagn::Report,
        span: diagn::Span,
        name: &str)
        -> Result<util::ItemRef<T>, ()>
    { panic!("STUB: not implemented") }

    pub fn try_get_by_name<S>(
        &self,
        ctx: &SymbolContext,
        hierarchy_level: usize,
        hierarchy: &[S])
        -> Option<util::ItemRef<T>>
        where S: std::borrow::Borrow<str> + std::fmt::Debug
    { panic!("STUB: not implemented") }

    pub fn get_by_name<S>(
        &self,
        report: &mut diagn::Report,
        span: diagn::Span,
        ctx: &SymbolContext,
        hierarchy_level: usize,
        hierarchy: &[S])
        -> Result<util::ItemRef<T>, ()>
        where S: std::borrow::Borrow<str> + std::fmt::Debug
    { panic!("STUB: not implemented") }

    pub fn get_current_label(
        &self,
        report: &mut diagn::Report,
        span: diagn::Span,
        ctx: &SymbolContext,
        hierarchy_level: usize)
        -> Result<util::ItemRef<T>, ()>
    { panic!("STUB: not implemented") }

    pub fn get_displayable_name<S>(
        &self,
        hierarchy_level: usize,
        hierarchy: &[S])
        -> String
        where S: std::borrow::Borrow<str>
    { panic!("STUB: not implemented") }

    pub fn generate_anonymous_name(&self) -> String
    { panic!("STUB: not implemented") }

    pub fn declare(
        &mut self,
        report: &mut diagn::Report,
        span: diagn::Span,
        opts: &asm::AssemblyOptions,
        ctx: &SymbolContext,
        bank_ref: Option<util::ItemRef<asm::Bankdef>>,
        name: String,
        hierarchy_level: usize,
        kind: SymbolKind)
        -> Result<util::ItemRef<T>, ()>
    { panic!("STUB: not implemented") }

    pub fn add_span_ref(
        &mut self,
        span: diagn::Span,
        item_ref: util::ItemRef<T>)
    { panic!("STUB: not implemented") }
}

impl SymbolContext
{
    pub const fn new_global() -> SymbolContext
    {
        SymbolContext {
            hierarchy: Vec::new(),
        }
    }
}