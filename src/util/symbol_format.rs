use crate::*;

impl util::SymbolManager<asm::Symbol>
{
    pub fn format_default(
        &self,
        decls: &asm::ItemDecls,
        defs: &asm::ItemDefs)
        -> String
	{ panic!("STUB: not implemented") }

    pub fn format_mesen_mlb(
        &self,
        decls: &asm::ItemDecls,
        defs: &asm::ItemDefs)
        -> String
	{ panic!("STUB: not implemented") }

    pub fn format<FnFormat>(
        &self,
        decls: &asm::ItemDecls,
        defs: &asm::ItemDefs,
        formatter: &mut FnFormat)
        -> String
        where FnFormat: FnMut(
            &mut String,
            &util::SymbolDecl<asm::Symbol>,
            &str,
            &util::BigInt)
            -> ()
	{ panic!("STUB: not implemented") }

    fn format_recursive<FnFormat>(
        &self,
        decls: &asm::ItemDecls,
        defs: &asm::ItemDefs,
        result: &mut String,
        children: &std::collections::HashMap<String, util::ItemRef<asm::Symbol>>,
        hierarchy: &mut Vec<String>,
        formatter: &mut FnFormat)
        where FnFormat: FnMut(
            &mut String,
            &util::SymbolDecl<asm::Symbol>,
            &str,
            &util::BigInt)
            -> ()
    { panic!("STUB: not implemented") }
}