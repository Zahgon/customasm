use crate::*;

#[derive(Debug)]
pub struct BitVec
{
    data: util::BigInt,
    len: usize,
    pub spans: Vec<BitVecSpan>,
}

#[derive(Clone, Debug)]
pub struct BitVecSpan
{
    pub addr: util::BigInt,
    pub offset: Option<usize>,
    pub size: usize,
    pub span: diagn::Span,
}

#[derive(Clone, Debug)]
pub struct BitVecBlock
{
    pub offset: usize,
    pub size: usize,
}

impl BitVec
{
	pub fn new() -> BitVec
	{ panic!("STUB: not implemented") }

    pub fn is_in_bounds(&self, index: usize) -> bool
    { panic!("STUB: not implemented") }
	
	pub fn write_bit(
        &mut self,
        index: usize,
        value: bool)
	{ panic!("STUB: not implemented") }
	
	pub fn read_bit(&self, index: usize) -> bool
	{ panic!("STUB: not implemented") }
	
	pub fn len(&self) -> usize
	{ panic!("STUB: not implemented") }
	
	pub fn write_bigint(
        &mut self,
        index: usize,
        bigint: &util::BigInt)
	{ panic!("STUB: not implemented") }
	
	pub fn write_bigint_with_span(
        &mut self,
        span: diagn::Span,
        offset: usize,
        addr: util::BigInt,
        bigint: &util::BigInt)
	{ panic!("STUB: not implemented") }
	
	pub fn mark_span(
        &mut self,
        offset: Option<usize>,
        size: usize,
        addr: util::BigInt,
        span: diagn::Span)
	{ panic!("STUB: not implemented") }
    
    pub fn to_bigint(&self) -> util::BigInt
    { panic!("STUB: not implemented") }

    pub fn get_blocks(&self) -> Vec<BitVecBlock>
    { panic!("STUB: not implemented") }
}

impl std::fmt::LowerHex for BitVec
{
    fn fmt(&self, f: &mut std::fmt::Formatter) -> Result<(), std::fmt::Error>
    { panic!("STUB: not implemented") }
}