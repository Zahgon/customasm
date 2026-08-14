use crate::*;

pub struct Command
{
	pub input_filenames: Vec<String>,
	pub output_groups: Vec<CommandOutput>,
	pub opts: asm::AssemblyOptions,
	pub quiet: bool,
	pub use_colors: bool,
	pub show_version: bool,
	pub show_help: bool,
}

pub struct CommandOutput
{
	pub format: Option<OutputFormat>,
	pub printout: bool,
	pub output_filename: Option<String>,
}

pub enum OutputFormat
{
	Binary,
	Annotated(util::FormatAnnotatedOptions),
	BinStr,
	HexStr,
	BinDump,
	HexDump,
	Mif,
	IntelHex {
		address_unit: usize,
	},
	ReadMemB(util::FormatReadMemOptions),
	ReadMemH(util::FormatReadMemOptions),
	List(util::FormatListOptions),
	DecComma,
	HexComma,
	DecSpace,
	HexSpace,
	DecC,
	HexC,
	LogiSim8,
	LogiSim16,
	AddressSpan,
	TCGame {
		base: usize,
		group: usize,
	},

	Symbols,
	SymbolsMesenMlb,
}

pub fn drive_from_commandline(
	args: &Vec<String>,
	fileserver: &mut dyn util::FileServer)
	-> Result<(), ()>
{ panic!("STUB: not implemented") }

pub fn drive(
	report: &mut diagn::Report,
	args: &Vec<String>,
	fileserver: &mut dyn util::FileServer)
	-> Result<asm::AssemblyResult, ()>
{ panic!("STUB: not implemented") }

pub fn drive_with_modified_command<F>(
	report: &mut diagn::Report,
	args: &Vec<String>,
	fileserver: &mut dyn util::FileServer,
	modify_command: F)
	-> Result<asm::AssemblyResult, ()>
	where F: Fn(&mut Command)
{ panic!("STUB: not implemented") }

fn assemble_with_command(
	report: &mut diagn::Report,
	fileserver: &mut dyn util::FileServer,
	command: &Command)
	-> Result<asm::AssemblyResult, ()>
{ panic!("STUB: not implemented") }

fn make_opts() -> getopts::Options
{ panic!("STUB: not implemented") }

fn parse_command(
	report: &mut diagn::Report,
	args: &Vec<String>)
	-> Result<Command, ()>
{ panic!("STUB: not implemented") }

fn derive_output_filename(
	report: &mut diagn::Report,
	format: &OutputFormat,
	input_filename: &str)
	-> Result<String, ()>
{ panic!("STUB: not implemented") }

pub fn parse_output_format(
	report: &mut diagn::Report,
	format_str: &str)
	-> Result<OutputFormat, ()>
{ panic!("STUB: not implemented") }

fn parse_define_arg(
	report: &mut diagn::Report,
	raw_str: &str)
	-> Result<asm::DriverSymbolDef, ()>
{ panic!("STUB: not implemented") }

pub fn format_output(
	report: &mut diagn::Report,
	fileserver: &dyn util::FileServer,
	decls: &asm::ItemDecls,
	defs: &asm::ItemDefs,
	output: &util::BitVec,
	format: &OutputFormat)
	-> Vec<u8>
{ panic!("STUB: not implemented") }

fn print_usage(use_colors: bool)
{ panic!("STUB: not implemented") }

fn print_version_short()
{ panic!("STUB: not implemented") }

fn print_version_full()
{ panic!("STUB: not implemented") }