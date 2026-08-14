use crate::*;

mod directive;

mod directive_addr;
pub use directive_addr::AstDirectiveAddr;

mod directive_align;
pub use directive_align::AstDirectiveAlign;

mod directive_assert;
pub use directive_assert::AstDirectiveAssert;

mod directive_bank;
pub use directive_bank::AstDirectiveBank;

mod directive_bankdef;
pub use directive_bankdef::AstDirectiveBankdef;

mod directive_bits;
pub use directive_bits::AstDirectiveBits;

mod directive_const;

mod directive_data;
pub use directive_data::AstDirectiveData;

mod directive_fn;
pub use directive_fn::{
    AstDirectiveFn,
    AstFnParameter,
};

mod directive_if;
pub use directive_if::AstDirectiveIf;

mod directive_include;
pub use directive_include::AstDirectiveInclude;

mod directive_labelalign;
pub use directive_labelalign::AstDirectiveLabelAlign;

mod directive_noemit;
pub use directive_noemit::AstDirectiveNoEmit;

mod directive_once;
pub use directive_once::AstDirectiveOnce;

mod directive_res;
pub use directive_res::AstDirectiveRes;

mod directive_ruledef;
pub use directive_ruledef::{
    AstDirectiveRuledef,
    AstRule,
    AstRulePatternPart,
    AstRuleParameter,
    AstRuleParameterType,
};

mod fields;
pub use fields::{
    AstFields,
    AstField,
};

mod instruction;
pub use instruction::AstInstruction;

mod symbol;
pub use symbol::{
    AstSymbol,
    AstSymbolKind,
    AstSymbolConstant,
};

#[derive(Clone, Debug)]
pub enum AstAny
{
    DirectiveAddr(AstDirectiveAddr),
    DirectiveAlign(AstDirectiveAlign),
    DirectiveAssert(AstDirectiveAssert),
    DirectiveBank(AstDirectiveBank),
    DirectiveBankdef(AstDirectiveBankdef),
    DirectiveBits(AstDirectiveBits),
    DirectiveData(AstDirectiveData),
    DirectiveFn(AstDirectiveFn),
    DirectiveIf(AstDirectiveIf),
    DirectiveInclude(AstDirectiveInclude),
    DirectiveLabelAlign(AstDirectiveLabelAlign),
    DirectiveNoEmit(AstDirectiveNoEmit),
    DirectiveOnce(AstDirectiveOnce),
    DirectiveRes(AstDirectiveRes),
    DirectiveRuledef(AstDirectiveRuledef),
    Instruction(AstInstruction),
    Symbol(AstSymbol),
}

#[derive(Clone, Debug)]
pub struct AstTopLevel
{
    pub nodes: Vec<AstAny>,
}

pub fn parse_many_and_resolve_includes<S>(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    fileserver: &mut dyn util::FileServer,
    root_filenames: &[S])
    -> Result<AstTopLevel, ()>
    where S: std::borrow::Borrow<str>
{ panic!("STUB: not implemented") }

pub fn parse_and_resolve_includes<S>(
    report: &mut diagn::Report,
    span: Option<diagn::Span>,
    opts: &asm::AssemblyOptions,
    fileserver: &mut dyn util::FileServer,
    root_filename: S,
    seen_filenames: &mut Vec<String>,
    once_filenames: &mut std::collections::HashSet<String>)
    -> Result<AstTopLevel, ()>
    where S: std::borrow::Borrow<str>
{ panic!("STUB: not implemented") }

pub fn parse(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    walker: &mut syntax::Walker)
    -> Result<AstTopLevel, ()>
{ panic!("STUB: not implemented") }

pub fn parse_nested_toplevel(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    walker: &mut syntax::Walker)
    -> Result<AstTopLevel, ()>
{ panic!("STUB: not implemented") }

fn parse_line(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    walker: &mut syntax::Walker)
    -> Result<Option<AstAny>, ()>
{ panic!("STUB: not implemented") }

impl AstAny
{
    pub fn span(&self) -> diagn::Span
    { panic!("STUB: not implemented") }
}