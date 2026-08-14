use crate::*;

mod bankdef;
pub use bankdef::Bankdef;

mod ruledef;
pub use ruledef::{
    Ruledef,
    Rule,
    RuleParameter,
    RuleParameterType,
    RulePattern,
    RulePatternPart,
};

mod ruledef_map;
pub use ruledef_map::{
    RuledefMap,
    RuledefMapEntry,
};

mod symbol;
pub use symbol::Symbol;

mod function;
pub use function::{
    Function,
    FunctionParameter,
};

mod instruction;
pub use instruction::Instruction;

mod data_block;
pub use data_block::DataElement;

mod res;
pub use res::ResDirective;

mod align;
pub use align::AlignDirective;

mod addr;
pub use addr::AddrDirective;

#[derive(Debug)]
pub struct ItemDefs
{
    pub symbols: DefList<Symbol>,
    pub bankdefs: DefList<Bankdef>,
    pub ruledefs: DefList<Ruledef>,
    pub ruledef_map: RuledefMap,
    pub functions: DefList<Function>,
    pub instructions: DefList<Instruction>,
    pub data_elems: DefList<DataElement>,
    pub res_directives: DefList<ResDirective>,
    pub align_directives: DefList<AlignDirective>,
    pub addr_directives: DefList<AddrDirective>,
}

#[derive(Debug)]
pub struct DefList<T>
{
    pub defs: Vec<Option<T>>,
}

impl<T> DefList<T>
{
    pub fn new() -> DefList<T>
    { panic!("STUB: not implemented") }

    pub fn define(&mut self, item_ref: util::ItemRef<T>, item: T)
    { panic!("STUB: not implemented") }

    pub fn len(&self) -> usize
    { panic!("STUB: not implemented") }

    pub fn get(&self, item_ref: util::ItemRef<T>) -> &T
    { panic!("STUB: not implemented") }

    pub fn get_mut(&mut self, item_ref: util::ItemRef<T>) -> &mut T
    { panic!("STUB: not implemented") }

    pub fn maybe_get(&self, item_ref: util::ItemRef<T>) -> Option<&T>
    { panic!("STUB: not implemented") }

    pub fn next_item_ref(&self) -> util::ItemRef<T>
    { panic!("STUB: not implemented") }
}

pub fn init() -> ItemDefs
{ panic!("STUB: not implemented") }

pub fn define_symbols(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    ast: &mut asm::parser::AstTopLevel,
    decls: &asm::decls::ItemDecls,
    defs: &mut asm::defs::ItemDefs)
    -> Result<(), ()>
{ panic!("STUB: not implemented") }

pub fn define_remaining(
    report: &mut diagn::Report,
    opts: &asm::AssemblyOptions,
    ast: &mut asm::parser::AstTopLevel,
    defs: &mut asm::defs::ItemDefs,
    decls: &mut asm::decls::ItemDecls)
    -> Result<(), ()>
{ panic!("STUB: not implemented") }