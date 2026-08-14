use crate::*;

#[derive(Clone, Debug)]
pub struct Token
{
	pub span: diagn::Span,
	pub kind: TokenKind,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum TokenKind
{
	Error,
	Whitespace,
	Comment,
	LineBreak,
	Identifier,
	Number,
	String,
	KeywordAsm,
	KeywordStruct,
	KeywordTrue,
	KeywordFalse,
	ParenOpen,
	ParenClose,
	BracketOpen,
	BracketClose,
	BraceOpen,
	BraceClose,
	Dot,
	Comma,
	Colon,
	ColonColon,
	ArrowRight,
	ArrowLeft,
	HeavyArrowRight,
	Hash,
	Equal,
	Plus,
	Minus,
	Asterisk,
	Slash,
	Percent,
	Question,
	Exclamation,
	Ampersand,
	VerticalBar,
	Circumflex,
	Tilde,
	Grave,
	At,
	DoubleAmpersand,
	DoubleVerticalBar,
	DoubleEqual,
	ExclamationEqual,
	LessThan,
	DoubleLessThan,
	LessThanEqual,
	GreaterThan,
	DoubleGreaterThan,
	TripleGreaterThan,
	GreaterThanEqual
}

impl TokenKind
{
	pub fn is_ignorable(self) -> bool
	{ panic!("STUB: not implemented") }
	
	pub fn is_allowed_pattern_token(self) -> bool
	{ panic!("STUB: not implemented") }
	
	pub fn printable(self) -> &'static str
	{ panic!("STUB: not implemented") }
}

pub fn decide_next_token(
	src: &str)
	-> (TokenKind, usize)
{ panic!("STUB: not implemented") }

#[derive(Clone)]
struct CharWalker<'a>
{
	src: &'a str,
	char_indices: std::str::CharIndices<'a>,
	current: char,
	length: usize,
}

impl<'a> CharWalker<'a>
{
	pub fn new(src: &'a str) -> CharWalker<'a>
	{ panic!("STUB: not implemented") }

	pub fn ended(&self) -> bool
	{ panic!("STUB: not implemented") }

	pub fn advance(&mut self)
	{ panic!("STUB: not implemented") }

	pub fn consume_if(&mut self, fn_test: fn(char) -> bool) -> bool
	{ panic!("STUB: not implemented") }

	pub fn consume_char(&mut self, wanted: char) -> bool
	{ panic!("STUB: not implemented") }

	pub fn consume_str(&mut self, wanted: &str) -> bool
	{ panic!("STUB: not implemented") }

	pub fn consume_while(
		&mut self,
		fn_start: fn(char) -> bool,
		fn_mid: fn(char) -> bool)
		-> bool
	{ panic!("STUB: not implemented") }

	pub fn consume_while_with_refinement(
		&mut self,
		fn_start: fn(char) -> bool,
		fn_mid: fn(char) -> bool,
		fn_accept: fn(char) -> bool)
		-> bool
	{ panic!("STUB: not implemented") }

	pub fn consume_until_char(&mut self, wanted: char)
	{ panic!("STUB: not implemented") }
}

fn check_for_whitespace(src: &str) -> Option<(TokenKind, usize)>
{ panic!("STUB: not implemented") }

fn check_for_comment(src: &str) -> Option<(TokenKind, usize)>
{ panic!("STUB: not implemented") }

fn check_for_identifier(src: &str) -> Option<(TokenKind, usize)>
{ panic!("STUB: not implemented") }

fn check_for_number(src: &str) -> Option<(TokenKind, usize)>
{ panic!("STUB: not implemented") }

fn check_for_string(src: &str) -> Option<(TokenKind, usize)>
{ panic!("STUB: not implemented") }

fn check_for_special(src: &str) -> Option<(TokenKind, usize)>
{ panic!("STUB: not implemented") }

pub fn is_whitespace(c: char) -> bool
{ panic!("STUB: not implemented") }

fn is_identifier_start(c: char) -> bool
{ panic!("STUB: not implemented") }

fn is_identifier_mid(c: char) -> bool
{ panic!("STUB: not implemented") }

fn is_number_start(c: char) -> bool
{ panic!("STUB: not implemented") }

fn is_number_mid(c: char) -> bool
{ panic!("STUB: not implemented") }

pub fn is_dec_number_start(c: char) -> bool
{ panic!("STUB: not implemented") }

pub fn is_dec_number_mid(c: char) -> bool
{ panic!("STUB: not implemented") }

fn is_bin_number_mid(c: char) -> bool
{ panic!("STUB: not implemented") }

fn is_hex_number_mid(c: char) -> bool
{ panic!("STUB: not implemented") }