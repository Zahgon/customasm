use crate::*;

#[derive(Clone)]
pub struct Walker<'src>
{
	src: &'src str,
    file_handle: util::FileServerHandle,
    span_offset: usize,

    cursor_index: usize,
    
    cursor_limit: usize,
}

impl<'src> Walker<'src>
{
	pub fn new(
        src: &'src str,
        src_file_handle: util::FileServerHandle,
        src_byte_offset: usize)
        -> Walker<'src>
	{ panic!("STUB: not implemented") }

    pub fn slice(
        &self,
        start_byte_index: usize,
        end_byte_index: usize)
        -> Walker<'src>
    { panic!("STUB: not implemented") }
	
	pub fn is_over(&self) -> bool
	{ panic!("STUB: not implemented") }

    pub fn advance_char(
        &mut self)
    { panic!("STUB: not implemented") }

    pub fn advance_to_token_end(
        &mut self,
        token: &syntax::Token)
    { panic!("STUB: not implemented") }
	
	pub fn skip_ignorable(&mut self)
	{ panic!("STUB: not implemented") }

    pub fn get_cursor_index(&self) -> usize
    { panic!("STUB: not implemented") }

    pub fn get_index_at_span_start(
        &self,
        span: diagn::Span)
        -> usize
    { panic!("STUB: not implemented") }

    pub fn get_index_at_span_end(
        &self,
        span: diagn::Span)
        -> usize
    { panic!("STUB: not implemented") }

    pub fn next_useful_index(&self) -> usize
    { panic!("STUB: not implemented") }

    pub fn get_span(
        &self,
        start_byte_index: usize,
        end_byte_index: usize)
        -> diagn::Span
    { panic!("STUB: not implemented") }

    pub fn get_cursor_span(&self) -> diagn::Span
    { panic!("STUB: not implemented") }

    pub fn get_full_span(&self) -> diagn::Span
    { panic!("STUB: not implemented") }

    pub fn get_excerpt(
        &self,
        start_byte_index: usize,
        end_byte_index: usize)
        -> &'src str
    { panic!("STUB: not implemented") }

    pub fn get_full_excerpt(&self) -> &'src str
    { panic!("STUB: not implemented") }

    pub fn get_span_excerpt(
        &self,
        span: diagn::Span)
        -> &'src str
    { panic!("STUB: not implemented") }

    pub fn get_cursor_limit(
        &self)
        -> usize
    { panic!("STUB: not implemented") }

    pub fn set_cursor_limit(
        &mut self,
        end: usize)
    { panic!("STUB: not implemented") }

    fn char_at(
        &self,
        byte_index: usize)
        -> char
    { panic!("STUB: not implemented") }

    pub fn next_char(
        &self)
        -> char
    { panic!("STUB: not implemented") }

    fn token_at(
        &self,
        byte_index: usize)
        -> syntax::Token
    { panic!("STUB: not implemented") }

    pub fn next_token(
        &self)
        -> syntax::Token
    { panic!("STUB: not implemented") }

    pub fn next_nth_token(
        &self,
        mut nth: usize)
        -> syntax::Token
    { panic!("STUB: not implemented") }

    pub fn next_nth_useful_token(
        &self,
        mut nth: usize)
        -> syntax::Token
    { panic!("STUB: not implemented") }

    fn next_useful_token(
        &self)
        -> syntax::Token
    { panic!("STUB: not implemented") }
	
	pub fn next_linebreak(
        &self)
        -> Option<syntax::Token>
	{ panic!("STUB: not implemented") }

	pub fn next_useful_is(
		&mut self,
        nth: usize,
		kind: syntax::TokenKind)
		-> bool
	{ panic!("STUB: not implemented") }

	pub fn maybe_expect(
		&mut self,
		kind: syntax::TokenKind)
		-> Option<syntax::Token>
	{ panic!("STUB: not implemented") }
	
	pub fn expect(
		&mut self,
		report: &mut diagn::Report,
		kind: syntax::TokenKind)
		-> Result<syntax::Token, ()>
	{ panic!("STUB: not implemented") }

	pub fn maybe_expect_char(
		&mut self,
		wanted_char: char)
		-> bool
	{ panic!("STUB: not implemented") }
	
	pub fn expect_linebreak(
        &mut self,
		report: &mut diagn::Report)
        -> Result<(), ()>
	{ panic!("STUB: not implemented") }
	
	pub fn maybe_expect_linebreak(&mut self) -> Option<()>
	{ panic!("STUB: not implemented") }

	pub fn advance_until_closing_brace(
		&mut self)
		-> Walker<'src>
	{ panic!("STUB: not implemented") }

	pub fn advance_until_linebreak(
		&mut self)
		-> Walker<'src>
	{ panic!("STUB: not implemented") }

	pub fn find_lookahead_char_index(
		&self,
        wanted_char: char)
		-> Option<usize>
	{ panic!("STUB: not implemented") }
}