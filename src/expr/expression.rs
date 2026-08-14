use crate::*;

#[derive(Clone, Debug)]
pub enum Expr
{
	Literal(diagn::Span, Value),
	Variable(diagn::Span, String),
	StructInit {
		span: diagn::Span,
		members_init: Vec<ExprStructMemberInit>,
	},
	NestingLevel {
		span: diagn::Span,
		nesting_level: usize,
	},
	MemberAccess {
		span: diagn::Span,
		lhs: Box<Expr>,
		member_name: String,
	},
	UnaryOp(diagn::Span, diagn::Span, UnaryOp, Box<Expr>),
	BinaryOp(diagn::Span, diagn::Span, BinaryOp, Box<Expr>, Box<Expr>),
	TernaryOp(diagn::Span, Box<Expr>, Box<Expr>, Box<Expr>),
	Slice(diagn::Span, diagn::Span, Box<Expr>, Box<Expr>, Box<Expr>),
	SliceShort(diagn::Span, diagn::Span, Box<Expr>, Box<Expr>),
	Block(diagn::Span, Vec<Expr>),
	Call(diagn::Span, Box<Expr>, Vec<Expr>),
	Asm(diagn::Span, asm::AstTopLevel),
}

#[derive(Clone, Debug)]
pub struct ExprStructMemberInit
{
	pub span: diagn::Span,
	pub name: String,
	pub value: Expr,
}

#[derive(Clone, Debug)]
pub enum Value
{
	Unknown(ValueMetadata),
	FailedConstraint(ValueMetadata, diagn::Message),
	Void(ValueMetadata),
	Integer(ValueMetadata, util::BigInt),
	Bool(ValueMetadata, bool),
	Struct(ValueMetadata, ValueStruct),
	ExprBuiltinFn(ValueMetadata, expr::ExprBuiltinFn),
	AsmBuiltinFn(ValueMetadata, asm::AsmBuiltinFn),
	Function(ValueMetadata, util::ItemRef<asm::Function>),
	Bankdef(ValueMetadata, util::ItemRef<asm::Bankdef>),
}

#[derive(Copy, Clone, Debug)]
pub struct ValueMetadata
{
	pub is_guess: bool,
	pub symbol_ref: Option<util::ItemRef<asm::Symbol>>,
	pub bank_ref: Option<util::ItemRef<asm::Bankdef>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ValueStruct
{
	pub members: Vec<ValueStructMember>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ValueStructMember
{
	pub name: String,
	pub value: Value,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum UnaryOp
{
	Neg,
	Not
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum BinaryOp
{
	Assign,
	
	Add, Sub, Mul, Div, Mod,
	Shl, Shr,
	And, Or, Xor,
	
	Eq, Ne,
	Lt, Le,
	Gt, Ge,
	
	LazyAnd, LazyOr,
	
	Concat
}

impl Expr
{
	pub fn span(&self) -> diagn::Span
	{ panic!("STUB: not implemented") }

	pub fn returned_value_span(&self) -> diagn::Span
	{ panic!("STUB: not implemented") }
}

impl ValueMetadata
{
	pub fn new() -> ValueMetadata
	{ panic!("STUB: not implemented") }

	pub fn is_guess(&self) -> bool
	{ panic!("STUB: not implemented") }

	pub fn statically_known(mut self) -> ValueMetadata
	{ panic!("STUB: not implemented") }

	pub fn mark_statically_known(&mut self)
	{ panic!("STUB: not implemented") }

	pub fn mark_statically_known_if(&mut self, resolved: bool)
	{ panic!("STUB: not implemented") }

	pub fn mark_guess(&mut self)
	{ panic!("STUB: not implemented") }

	pub fn mark_derived_from(&mut self, other: &ValueMetadata)
	{ panic!("STUB: not implemented") }
}

impl Value
{
	pub fn type_name(&self) -> &str
	{ panic!("STUB: not implemented") }

	pub fn is_unknown(&self) -> bool
	{ panic!("STUB: not implemented") }

	pub fn should_propagate(&self) -> bool
	{ panic!("STUB: not implemented") }

	pub fn is_stable(&self, previous: &expr::Value) -> bool
	{ panic!("STUB: not implemented") }

	pub fn make_literal(&self) -> Expr
	{ panic!("STUB: not implemented") }

	pub fn make_unknown() -> Value
	{ panic!("STUB: not implemented") }

	pub fn make_void() -> Value
	{ panic!("STUB: not implemented") }

	pub fn make_integer<T: Into<util::BigInt>>(value: T) -> Value
	{ panic!("STUB: not implemented") }

	pub fn make_maybe_integer<T: Into<util::BigInt>>(maybe_value: Option<T>) -> Value
	{ panic!("STUB: not implemented") }

	pub fn make_bool(value: bool) -> Value
	{ panic!("STUB: not implemented") }

	pub fn make_struct(value: ValueStruct) -> Value
	{ panic!("STUB: not implemented") }

	pub fn make_bankdef(value: util::ItemRef<asm::Bankdef>) -> Value
	{ panic!("STUB: not implemented") }

	#[must_use]
	pub fn with_metadata(mut self, metadata: ValueMetadata) -> Value
	{ panic!("STUB: not implemented") }

	#[must_use]
	pub fn statically_known(mut self) -> Value
	{ panic!("STUB: not implemented") }

	#[must_use]
	pub fn statically_known_if(mut self, resolved: bool) -> Value
	{ panic!("STUB: not implemented") }

	#[must_use]
	pub fn as_guess(mut self) -> Value
	{ panic!("STUB: not implemented") }

	pub fn mark_guess(&mut self)
	{ panic!("STUB: not implemented") }

	#[must_use]
	pub fn derived_from(mut self, other: &Value) -> Value
	{ panic!("STUB: not implemented") }

	pub fn mark_derived_from(&mut self, other: &Value)
	{ panic!("STUB: not implemented") }

	#[must_use]
	pub fn with_symbol_ref(mut self, symbol_ref: util::ItemRef<asm::Symbol>) -> Value
	{ panic!("STUB: not implemented") }

	#[must_use]
	pub fn with_bank_ref(mut self, bank_ref: util::ItemRef<asm::Bankdef>) -> Value
	{ panic!("STUB: not implemented") }

	pub fn is_guess(&self) -> bool
	{ panic!("STUB: not implemented") }

	pub fn get_metadata(&self) -> &ValueMetadata
	{ panic!("STUB: not implemented") }

	pub fn get_mut_metadata(&mut self) -> &mut ValueMetadata
	{ panic!("STUB: not implemented") }

	pub fn get_bigint(&self) -> Option<util::BigInt>
	{ panic!("STUB: not implemented") }

	pub fn unwrap_bigint(
		&self)
		-> &util::BigInt
	{ panic!("STUB: not implemented") }

	pub fn expect_bigint(
		&self,
		report: &mut diagn::Report,
		span: diagn::Span)
		-> Result<&util::BigInt, ()>
	{ panic!("STUB: not implemented") }

	pub fn expect_bigint_mut(
		&mut self,
		report: &mut diagn::Report,
		span: diagn::Span)
		-> Result<&mut util::BigInt, ()>
	{ panic!("STUB: not implemented") }

	pub fn expect_sized_bigint(
		&self,
		report: &mut diagn::Report,
		span: diagn::Span)
		-> Result<&util::BigInt, ()>
	{ panic!("STUB: not implemented") }

	pub fn expect_sized_integerlike(
		&self,
		report: &mut diagn::Report,
		span: diagn::Span)
		-> Result<(util::BigInt, usize), ()>
	{ panic!("STUB: not implemented") }

	pub fn expect_error_or_bigint(
		self,
		report: &mut diagn::Report,
		span: diagn::Span)
		-> Result<expr::Value, ()>
	{ panic!("STUB: not implemented") }

	pub fn expect_error_or_sized_bigint(
		self,
		report: &mut diagn::Report,
		span: diagn::Span)
		-> Result<expr::Value, ()>
	{ panic!("STUB: not implemented") }

	pub fn expect_error_or_bool(
		self,
		report: &mut diagn::Report,
		span: diagn::Span)
		-> Result<expr::Value, ()>
	{ panic!("STUB: not implemented") }

	pub fn as_usize(&self) -> Option<usize>
	{ panic!("STUB: not implemented") }

	pub fn expect_usize(
		&self,
		report: &mut diagn::Report,
		span: diagn::Span)
		-> Result<usize, ()>
	{ panic!("STUB: not implemented") }

	pub fn expect_error_or_usize(
		self,
		report: &mut diagn::Report,
		span: diagn::Span)
		-> Result<expr::Value, ()>
	{ panic!("STUB: not implemented") }

	pub fn expect_nonzero_usize(
		&self,
		report: &mut diagn::Report,
		span: diagn::Span)
		-> Result<usize, ()>
	{ panic!("STUB: not implemented") }

	pub fn expect_bool(
		&self,
		report: &mut diagn::Report,
		span: diagn::Span)
		-> Result<bool, ()>
	{ panic!("STUB: not implemented") }

	pub fn expect_string(
		&self,
		report: &mut diagn::Report,
		span: diagn::Span)
		-> Result<String, ()>
	{ panic!("STUB: not implemented") }

	pub fn convert_string_encoding(
		&self,
		report: &mut diagn::Report,
		span: diagn::Span,
		to_encoding: &str)
		-> Result<expr::Value, ()>
	{ panic!("STUB: not implemented") }
}

impl std::cmp::PartialEq for Value
{
	fn eq(&self, other: &Value) -> bool
	{ panic!("STUB: not implemented") }
}

impl std::fmt::Display for expr::Value
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
    { panic!("STUB: not implemented") }
}