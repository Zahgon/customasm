use crate::*;

pub fn parse(
    report: &mut diagn::Report,
    walker: &mut syntax::Walker)
    -> Result<expr::Expr, ()>
{ panic!("STUB: not implemented") }

pub fn parse_optional(
    walker: &mut syntax::Walker)
    -> Option<expr::Expr>
{ panic!("STUB: not implemented") }
	
pub fn parse_optional_decimal_usize_greedy(
    walker: &mut syntax::Walker)
	-> Option<expr::Expr>
{ panic!("STUB: not implemented") }

struct ExpressionParser<'a, 'src: 'a>
{
    report: &'a mut diagn::Report,
	walker: &'a mut syntax::Walker<'src>,
	recursion_depth: usize,
}

impl<'a, 'src> ExpressionParser<'a, 'src>
{
	pub fn new(
        report: &'a mut diagn::Report,
        walker: &'a mut syntax::Walker<'src>)
        -> ExpressionParser<'a, 'src>
	{ panic!("STUB: not implemented") }

	pub fn check_recursion_limit(&mut self) -> Result<(), ()>
	{ panic!("STUB: not implemented") }
	
	pub fn parse_expr(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_unary_ops<F>(
		&mut self,
		ops: &[(syntax::TokenKind, expr::UnaryOp)],
		parse_inner: F)
		-> Result<expr::Expr, ()>
		where F: Fn(&mut ExpressionParser<'a, 'src>) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_binary_ops<F>(
		&mut self,
		ops: &[(syntax::TokenKind, expr::BinaryOp)],
		parse_inner: F)
		-> Result<expr::Expr, ()>
		where F: Fn(&mut ExpressionParser<'a, 'src>) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_right_associative_binary_ops<F>(&mut self, ops: &[(syntax::TokenKind, expr::BinaryOp)], parse_inner: F) -> Result<expr::Expr, ()>
	where F: Fn(&mut ExpressionParser<'a, 'src>) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_ternary_conditional(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_assignment(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_concat(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_lazy_or(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_lazy_and(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_relational(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_binary_or(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_binary_xor(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_binary_and(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_shifts(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_addition(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_multiplication(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_slice(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_slice_short(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_unary(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_member_access(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_call(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_leaf(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_block(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_parenthesized(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_variable(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
		
	fn parse_nested_label(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_number(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_boolean_true(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_boolean_false(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_string(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_asm(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
	
	fn parse_struct_init(&mut self) -> Result<expr::Expr, ()>
	{ panic!("STUB: not implemented") }
}