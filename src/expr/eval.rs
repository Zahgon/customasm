use crate::*;

#[derive(Clone)]
pub struct EvalContext<'opts>
{
	pub opts: &'opts asm::AssemblyOptions,
	locals: std::collections::HashMap<String, expr::Value>,
	token_substs: std::collections::HashMap<String, String>,
	recursion_depth: usize,
}

pub static ASM_SUBSTITUTION_VARIABLE: &'static str = "$subst";

impl<'opts> EvalContext<'opts>
{
	pub fn new(opts: &'opts asm::AssemblyOptions) -> EvalContext<'opts>
	{ panic!("STUB: not implemented") }

	pub fn new_deepened<'a>(from: &'a EvalContext<'opts>) -> EvalContext<'opts>
	{ panic!("STUB: not implemented") }

	pub fn get_recursion_depth(&self) -> usize
	{ panic!("STUB: not implemented") }

	pub fn check_recursion_depth_limit(
		&self,
		report: &mut diagn::Report,
		span: diagn::Span)
		-> Result<(), ()>
	{ panic!("STUB: not implemented") }
	
	pub fn set_local<S>(
		&mut self,
		name: S,
		value: expr::Value)
		where S: Into<String>
	{ panic!("STUB: not implemented") }
	
	pub fn get_local(
		&self,
		name: &str)
		-> Option<expr::Value>
	{ panic!("STUB: not implemented") }
	
	pub fn set_token_subst<S>(
		&mut self,
		name: S,
		excerpt: String)
		where S: Into<String>
	{ panic!("STUB: not implemented") }
	
	pub fn get_token_subst<'a>(
		&'a self,
		name: &str)
		-> Option<std::borrow::Cow<'a, String>>
	{ panic!("STUB: not implemented") }

	pub fn new_asm_subst(&self) -> String
	{ panic!("STUB: not implemented") }
}

pub type EvalProvider<'provider> =
	&'provider mut dyn for<'query, 'opts> FnMut(EvalQuery<'query, 'opts>) -> Result<expr::Value, ()>;

pub enum EvalQuery<'a, 'opts>
{
	CtxLabel(&'a mut EvalCtxLabelQuery<'a>),
	Variable(&'a mut EvalVariableQuery<'a>),
	Member(&'a mut EvalMemberQuery<'a>),
	Function(&'a mut EvalFunctionQuery<'a, 'opts>),
	AsmBlock(&'a mut EvalAsmBlockQuery<'a, 'opts>),
}

pub struct EvalCtxLabelQuery<'a>
{
	pub report: &'a mut diagn::Report,
	pub nesting_level: usize,
	pub span: diagn::Span,
}

pub struct EvalVariableQuery<'a>
{
	pub report: &'a mut diagn::Report,
	pub opts: &'a asm::AssemblyOptions,
	pub hierarchy_level: usize,
	pub hierarchy: &'a Vec<String>,
	pub span: diagn::Span,
}

pub struct EvalMemberQuery<'a>
{
	pub report: &'a mut diagn::Report,
	pub value: expr::Value,
	pub member_name: &'a str,
	pub span: diagn::Span,
}

pub struct EvalFunctionQuery<'a, 'opts>
{
	pub report: &'a mut diagn::Report,
	pub func: expr::Value,
	pub args: Vec<EvalFunctionQueryArgument>,
	pub span: diagn::Span,
	pub eval_ctx: &'a mut EvalContext<'opts>,
}

impl<'a, 'opts> EvalFunctionQuery<'a, 'opts>
{
	pub fn ensure_arg_number(
		&mut self,
		expected_arg_number: usize)
		-> Result<(), ()>
	{ panic!("STUB: not implemented") }

	pub fn ensure_min_max_arg_number(
		&mut self,
		minimum_expected_arg_number: usize,
		maximum_expected_arg_number: usize,
	) -> Result<(), ()> { panic!("STUB: not implemented") }
}

pub struct EvalFunctionQueryArgument
{
	pub value: expr::Value,
	pub span: diagn::Span,
}

pub struct EvalAsmBlockQuery<'a, 'opts>
{
	pub report: &'a mut diagn::Report,
	pub ast: &'a asm::AstTopLevel,
	pub span: diagn::Span,
	pub eval_ctx: &'a mut EvalContext<'opts>,
}

pub fn dummy_eval_query(
	query: expr::EvalQuery)
	-> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn dummy_eval_ctxlabel(
	query: &mut EvalCtxLabelQuery)
	-> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn dummy_eval_var(
	query: &mut EvalVariableQuery)
	-> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn dummy_eval_member(
	query: &mut EvalMemberQuery)
	-> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn dummy_eval_fn(
	query: &mut EvalFunctionQuery)
	-> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

pub fn dummy_eval_asm(
	query: &mut EvalAsmBlockQuery)
	-> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

macro_rules! propagate {
	($expr: expr) => {
		{
			let value: expr::Value = $expr;

			if value.should_propagate()
			{
				return Ok(value)
			}
			else
			{
				value
			}
		}
	};
}

impl expr::Expr
{
	pub fn try_eval_usize<'provider>(
		&self,
		opts: &asm::AssemblyOptions)
		-> Option<usize>
	{ panic!("STUB: not implemented") }

	pub fn eval_nonzero_usize<'provider>(
		&self,
		report: &mut diagn::Report,
		opts: &asm::AssemblyOptions,
		provider: EvalProvider<'provider>)
		-> Result<usize, ()>
	{ panic!("STUB: not implemented") }

	pub fn eval_bigint<'provider>(
		&self,
		report: &mut diagn::Report,
		opts: &asm::AssemblyOptions,
		provider: EvalProvider<'provider>)
		-> Result<util::BigInt, ()>
	{ panic!("STUB: not implemented") }

	pub fn eval<'provider>(
		&self,
		report: &mut diagn::Report,
		opts: &asm::AssemblyOptions,
		provider: EvalProvider<'provider>)
		-> Result<expr::Value, ()>
	{ panic!("STUB: not implemented") }

	pub fn eval_with_ctx<'provider>(
		&self,
		report: &mut diagn::Report,
		ctx: &mut EvalContext,
		provider: EvalProvider<'provider>)
		-> Result<expr::Value, ()>
	{ panic!("STUB: not implemented") }
}

fn eval_binary_op<'provider>(
	report: &mut diagn::Report,
	ctx: &mut EvalContext,
	provider: EvalProvider<'provider>,
	lhs_expr: &expr::Expr,
	rhs_expr: &expr::Expr,
	op: expr::BinaryOp,
	span: diagn::Span)
	-> Result<expr::Value, ()>
{ panic!("STUB: not implemented") }

impl expr::Value
{
	pub fn min_size(&self) -> usize
	{ panic!("STUB: not implemented") }
	
	pub fn get_bit(&self, index: usize) -> bool
	{ panic!("STUB: not implemented") }
}