use crate::*;

const MAX_PREFIX_SIZE: usize = 4;

pub type RuledefMapPrefix = [char; MAX_PREFIX_SIZE];

#[derive(Debug)]
pub struct RuledefMap
{
    
    prefixes_to_rules: std::collections::HashMap<RuledefMapPrefix, Vec<RuledefMapEntry>>,
}

#[derive(Copy, Clone, Debug)]
pub struct RuledefMapEntry
{
    pub ruledef_ref: util::ItemRef<asm::Ruledef>,
    pub rule_ref: util::ItemRef<asm::Rule>,
}

impl RuledefMap
{
    pub fn new() -> RuledefMap
    { panic!("STUB: not implemented") }

    pub fn build(
        &mut self,
        ruledefs: &asm::defs::DefList<asm::Ruledef>)
    { panic!("STUB: not implemented") }

    fn insert(
        &mut self,
        ruledef_ref: util::ItemRef<asm::Ruledef>,
        rule_ref: util::ItemRef<asm::Rule>,
        rule: &asm::Rule)
    { panic!("STUB: not implemented") }

    pub fn parse_prefix(
        mut walker: syntax::Walker)
        -> RuledefMapPrefix
    { panic!("STUB: not implemented") }

    pub fn query_prefixed(
        &self,
        prefix: RuledefMapPrefix)
        -> [&[RuledefMapEntry]; MAX_PREFIX_SIZE + 1]
    { panic!("STUB: not implemented") }
}