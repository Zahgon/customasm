use crate::*;

pub mod parser;
pub use parser::{
    AstAny,
    AstDirectiveAddr,
    AstDirectiveAlign,
    AstDirectiveAssert,
    AstDirectiveBank,
    AstDirectiveBankdef,
    AstDirectiveBits,
    AstDirectiveData,
    AstDirectiveFn,
    AstDirectiveInclude,
    AstDirectiveLabelAlign,
    AstDirectiveNoEmit,
    AstDirectiveOnce,
    AstDirectiveRes,
    AstDirectiveRuledef,
    AstField,
    AstFields,
    AstFnParameter,
    AstInstruction,
    AstSymbol,
    AstSymbolKind,
    AstSymbolConstant,
    AstRule,
    AstRuleParameter,
    AstRuleParameterType,
    AstRulePatternPart,
    AstTopLevel,
};

pub mod decls;
pub use decls::ItemDecls;

pub mod defs;
pub use defs::{
    ItemDefs,
    Bankdef,
    Ruledef,
    RuledefMap,
    RuledefMapEntry,
    Rule,
    RuleParameter,
    RuleParameterType,
    RulePattern,
    RulePatternPart,
    Symbol,
    Function,
    FunctionParameter,
    Instruction,
    DataElement,
    ResDirective,
    AlignDirective,
    AddrDirective,
};

pub mod matcher;
pub use matcher::{
    InstructionMatches,
    InstructionMatch,
    InstructionMatchResolution,
    InstructionArgument,
    InstructionArgumentKind,
};

pub mod resolver;
pub use resolver::{
    AsmBuiltinFn,
    ResolutionState,
    ResolveIterator,
    ResolverContext,
    ResolverNode,
};

pub mod output;

pub struct AssemblyResult
{
    pub error: bool,
    pub ast: Option<asm::AstTopLevel>,
    pub decls: Option<asm::ItemDecls>,
    pub defs: Option<asm::ItemDefs>,
    pub output: Option<util::BitVec>,
    pub iterations_taken: Option<usize>,
}

pub struct AssemblyOptions
{
    pub max_iterations: usize,
    pub use_legacy_behavior: bool,
    pub debug_iterations: bool,
    pub optimize_statically_known: bool,
    pub optimize_instruction_matching: bool,

    pub driver_symbol_defs: Vec<DriverSymbolDef>,
}

pub struct DriverSymbolDef
{
    pub name: String,
    pub value: expr::Value,
}

impl AssemblyResult
{
    pub fn new() -> AssemblyResult
    { panic!("STUB: not implemented") }
}

impl AssemblyOptions
{
    pub fn new() -> AssemblyOptions
    { panic!("STUB: not implemented") }
}

pub fn assemble<S>(
    report: &mut diagn::Report,
    opts: &AssemblyOptions,
    fileserver: &mut dyn util::FileServer,
    root_filenames: &[S])
    -> AssemblyResult
    where S: std::borrow::Borrow<str>
{ panic!("STUB: not implemented") }

fn check_unused_defines(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    decls: &asm::ItemDecls)
    -> Result<(), ()>
{ panic!("STUB: not implemented") }

pub fn is_reserved_name(
    name: &str,
    opts: &asm::AssemblyOptions)
    -> bool
{ panic!("STUB: not implemented") }

pub fn check_reserved_name(
    report: &mut diagn::Report,
    span: diagn::Span,
    opts: &asm::AssemblyOptions,
    name: &str)
    -> Result<(), ()>
{ panic!("STUB: not implemented") }