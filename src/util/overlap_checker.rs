use crate::*;

#[derive(Debug)]
pub struct OverlapChecker
{
    entries: Vec<OverlapCheckerEntry>,
}

#[derive(Debug)]
struct OverlapCheckerEntry
{
    pub position: usize,
    pub size: usize,
    pub span: diagn::Span,
}

impl OverlapChecker
{
	pub fn new() -> OverlapChecker
	{ panic!("STUB: not implemented") }

    pub fn check_and_insert(
        &mut self,
        report: &mut diagn::Report,
        span: diagn::Span,
        position: usize,
        size: usize)
        -> Result<(), ()>
    { panic!("STUB: not implemented") }

    fn check_overlap(
        &self,
        position: usize,
        size: usize)
        -> (usize, Option<&OverlapCheckerEntry>)
    { panic!("STUB: not implemented") }
}