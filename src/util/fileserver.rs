use crate::*;

pub type FileServerHandle = usize;

pub const FILESERVER_MOCK_WRITE_FILENAME_SUFFIX: &str = "_written";

pub trait FileServer
{
	fn get_handle(
		&mut self,
		report: &mut diagn::Report,
		span: Option<diagn::Span>,
		filename: &str)
		-> Result<FileServerHandle, ()>;

	fn get_handle_unwrap(
		&mut self,
		filename: &str)
		-> FileServerHandle
	{ panic!("STUB: not implemented") }

	fn get_filename(
		&self,
		file_handle: FileServerHandle)
		-> &str;

	fn get_bytes(
		&self,
		report: &mut diagn::Report,
		span: Option<diagn::Span>,
		file_handle: FileServerHandle)
		-> Result<Vec<u8>, ()>;

	fn get_bytes_unwrap(
		&self,
		file_handle: FileServerHandle)
		-> Vec<u8>
	{ panic!("STUB: not implemented") }
	
	fn get_str(
		&self,
		report: &mut diagn::Report,
		span: Option<diagn::Span>,
		file_handle: FileServerHandle)
		-> Result<String, ()>
	{ panic!("STUB: not implemented") }
	
	fn get_str_unwrap(
		&self,
		file_handle: FileServerHandle)
		-> String
	{ panic!("STUB: not implemented") }
	
	fn write_bytes(
		&mut self,
		report: &mut diagn::Report,
		span: Option<diagn::Span>,
		filename: &str,
		data: &Vec<u8>)
		-> Result<(), ()>;
	
	fn get_excerpt(
		&self,
		span: diagn::Span)
		-> String
	{ panic!("STUB: not implemented") }
}

pub struct FileServerMock
{
	handles: std::collections::HashMap<String, FileServerHandle>,
	handles_to_filename: Vec<String>,
	files: Vec<Vec<u8>>,
}

pub struct FileServerReal
{
	handles: std::collections::HashMap<String, FileServerHandle>,
	handles_to_filename: Vec<String>,
	std_files: Vec<Option<&'static str>>,
}

impl FileServerMock
{
	pub fn new() -> FileServerMock
	{ panic!("STUB: not implemented") }

	pub fn add_std_files(
		&mut self,
		entries: &[(&str, &str)])
	{ panic!("STUB: not implemented") }
	
	pub fn add<S, T>(
		&mut self,
		filename: S,
		contents: T)
		where S: Into<String>, T: Into<Vec<u8>>
	{ panic!("STUB: not implemented") }
}

impl FileServerReal
{
	pub fn new() -> FileServerReal
	{ panic!("STUB: not implemented") }

	pub fn add_std_files(
		&mut self,
		entries: &[(&str, &'static str)])
	{ panic!("STUB: not implemented") }
	
	pub fn add<S>(
		&mut self,
		filename: S,
		contents: &'static str)
		where S: Into<String>
	{ panic!("STUB: not implemented") }
}

impl FileServer for FileServerMock
{
	fn get_handle(
		&mut self,
		report: &mut diagn::Report,
		span: Option<diagn::Span>,
		filename: &str)
		-> Result<FileServerHandle, ()>
	{ panic!("STUB: not implemented") }

	fn get_filename(
		&self,
		file_handle: FileServerHandle)
		-> &str
	{ panic!("STUB: not implemented") }

	fn get_bytes(
		&self,
		_report: &mut diagn::Report,
		_span: Option<diagn::Span>,
		file_handle: FileServerHandle)
		-> Result<Vec<u8>, ()>
	{ panic!("STUB: not implemented") }
	
	fn write_bytes(
		&mut self,
		_report: &mut diagn::Report,
		_span: Option<diagn::Span>,
		filename: &str,
		data: &Vec<u8>)
		-> Result<(), ()>
	{ panic!("STUB: not implemented") }
}

impl FileServer for FileServerReal
{
	fn get_handle(
		&mut self,
		report: &mut diagn::Report,
		span: Option<diagn::Span>,
		filename: &str)
		-> Result<FileServerHandle, ()>
	{ panic!("STUB: not implemented") }

	fn get_filename(
		&self,
		file_handle: FileServerHandle)
		-> &str
	{ panic!("STUB: not implemented") }

	fn get_bytes(
		&self,
		report: &mut diagn::Report,
		span: Option<diagn::Span>,
		file_handle: FileServerHandle)
		-> Result<Vec<u8>, ()>
	{ panic!("STUB: not implemented") }
	
	fn write_bytes(
		&mut self,
		report: &mut diagn::Report,
		span: Option<diagn::Span>,
		filename: &str,
		data: &Vec<u8>)
		-> Result<(), ()>
	{ panic!("STUB: not implemented") }
}

fn report_error<S>(
	report: &mut diagn::Report,
	span: Option<diagn::Span>,
	descr: S)
	where S: Into<String>
{ panic!("STUB: not implemented") }