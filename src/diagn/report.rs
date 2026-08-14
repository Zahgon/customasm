use crate::*;

#[derive(Clone)]
pub struct Report
{
	messages: Vec<Message>,
	parents: Vec<Message>,
	parent_cap: Vec<usize>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Message
{
	pub descr: String,
	pub kind: MessageKind,
	pub span: Option<diagn::Span>,
	pub short_excerpt: bool,
	pub inner: Vec<Message>,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum MessageKind
{
	Error,
	Warning,
	Note,
}

struct LineInfo
{
	line1: usize,
	col1: usize,
	line2: usize,
	col2: usize,
	excerpt_line1: usize,
	excerpt_line2: usize,
	label_width: usize,
}

impl Message
{
	pub fn error<S>(descr: S) -> Message
	where S: Into<String>
	{ panic!("STUB: not implemented") }
	
	pub fn error_span<S>(descr: S, span: diagn::Span) -> Message
	where S: Into<String>
	{ panic!("STUB: not implemented") }
	
	pub fn warning<S>(descr: S) -> Message
	where S: Into<String>
	{ panic!("STUB: not implemented") }
	
	pub fn warning_span<S>(descr: S, span: diagn::Span) -> Message
	where S: Into<String>
	{ panic!("STUB: not implemented") }
	
	pub fn note<S>(descr: S) -> Message
	where S: Into<String>
	{ panic!("STUB: not implemented") }
	
	pub fn note_span<S>(descr: S, span: diagn::Span) -> Message
	where S: Into<String>
	{ panic!("STUB: not implemented") }
	
	pub fn short_note_span<S>(descr: S, span: diagn::Span) -> Message
	where S: Into<String>
	{ panic!("STUB: not implemented") }
	
	pub fn len_with_inner(&self) -> usize
	{ panic!("STUB: not implemented") }

	pub fn fuse_topmost(msgs: Vec<Message>) -> Message
	{ panic!("STUB: not implemented") }
}

impl MessageKind
{
	fn get_label(&self) -> &'static str
	{ panic!("STUB: not implemented") }
	
	fn apply_color(
		&self,
		styler: &mut util::StringStyler)
	{ panic!("STUB: not implemented") }
}

impl Report
{
	pub fn new() -> Report
	{ panic!("STUB: not implemented") }

	pub fn transfer_to(&mut self, other: &mut Report)
	{ panic!("STUB: not implemented") }
	
	pub fn wrap_in_parents_capped(
		&self,
		mut msg: Message)
		-> Message
	{ panic!("STUB: not implemented") }
	
	pub fn wrap_in_parents(
		&self,
		mut msg: Message)
		-> Message
	{ panic!("STUB: not implemented") }
	
	pub fn wrap_in_parents_dedup(
		&self,
		mut msg: Message)
		-> Message
	{ panic!("STUB: not implemented") }
	
	pub fn message(&mut self, msg: Message)
	{ panic!("STUB: not implemented") }
	
	pub fn message_without_parents(&mut self, msg: Message)
	{ panic!("STUB: not implemented") }
	
	pub fn message_with_parents_dedup(
		&mut self,
		msg: Message)
	{ panic!("STUB: not implemented") }
	
	pub fn push_multiple(&mut self, mut msgs: Vec<Message>)
	{ panic!("STUB: not implemented") }

	pub fn stop_at_errors(&self) -> Result<(), ()>
	{ panic!("STUB: not implemented") }
	
	pub fn error<S>(&mut self, descr: S)
	where S: Into<String>
	{ panic!("STUB: not implemented") }
	
	pub fn error_span<S>(&mut self, descr: S, span: diagn::Span)
	where S: Into<String>
	{ panic!("STUB: not implemented") }
	
	pub fn warning<S>(&mut self, descr: S)
	where S: Into<String>
	{ panic!("STUB: not implemented") }
	
	pub fn warning_span<S>(&mut self, descr: S, span: diagn::Span)
	where S: Into<String>
	{ panic!("STUB: not implemented") }
	
	pub fn note<S>(&mut self, descr: S)
	where S: Into<String>
	{ panic!("STUB: not implemented") }
	
	pub fn note_span<S>(&mut self, descr: S, span: diagn::Span)
	where S: Into<String>
	{ panic!("STUB: not implemented") }
	
	pub fn push_parent<S>(&mut self, descr: S, span: diagn::Span)
	where S: Into<String>
	{ panic!("STUB: not implemented") }
	
	pub fn push_parent_note<S>(&mut self, descr: S, span: diagn::Span)
	where S: Into<String>
	{ panic!("STUB: not implemented") }
	
	pub fn push_parent_short_note<S>(&mut self, descr: S, span: diagn::Span)
	where S: Into<String>
	{ panic!("STUB: not implemented") }
	
	pub fn pop_parent(&mut self)
	{ panic!("STUB: not implemented") }
	
	pub fn push_parent_cap(&mut self)
	{ panic!("STUB: not implemented") }
	
	pub fn pop_parent_cap(&mut self)
	{ panic!("STUB: not implemented") }
	
	pub fn len(&self) -> usize
	{ panic!("STUB: not implemented") }
	
	pub fn len_with_inner(&self) -> usize
	{ panic!("STUB: not implemented") }
	
	pub fn has_messages(&self) -> bool
	{ panic!("STUB: not implemented") }
	
	pub fn has_errors(&self) -> bool
	{ panic!("STUB: not implemented") }
	
	pub fn has_message_at(&self, fileserver: &mut dyn util::FileServer, filename: &str, kind: MessageKind, line: usize, error_excerpt: &str) -> bool
	{ panic!("STUB: not implemented") }
	
	pub fn has_error_at(&self, fileserver: &mut dyn util::FileServer, filename: &str, line: usize, error_excerpt: &str) -> bool
	{ panic!("STUB: not implemented") }
	
	pub fn has_first_error_at(&self, fileserver: &mut dyn util::FileServer, filename: &str, line: usize, error_excerpt: &str) -> bool
	{ panic!("STUB: not implemented") }
	
	fn msg_has_error_at(
		&self,
		msg: &Message,
		fileserver: &mut dyn util::FileServer,
		filename: &str,
		kind: MessageKind,
		line: usize,
		error_excerpt: &str)
		-> bool
	{ panic!("STUB: not implemented") }
	
	pub fn print_all(
		&self,
		writer: &mut dyn std::io::Write,
		fileserver: &dyn util::FileServer,
		use_colors: bool)
	{ panic!("STUB: not implemented") }
	
	fn print_msg(
		&self,
		styler: &mut util::StringStyler,
		fileserver: &dyn util::FileServer,
		msg: &Message,
		indent: usize)
	{ panic!("STUB: not implemented") }

	fn get_line_info(
		&self,
		fileserver: &dyn util::FileServer,
		span: &diagn::Span,
		msg: &Message)
		-> LineInfo
	{ panic!("STUB: not implemented") }
	
	fn print_msg_src(
		&self,
		styler: &mut util::StringStyler,
		fileserver: &dyn util::FileServer,
		msg: &Message,
		indent: usize)
		-> usize
	{ panic!("STUB: not implemented") }
}