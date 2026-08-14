use crate::*;

pub struct FormatListOptions
{
	pub base: usize,
	pub digits_per_group: usize,
	pub groups_per_group2: usize,
	pub str_before: String,
	pub str_after: String,
	pub str_between_groups: String,
	pub str_between_groups2: String,
}

pub struct FormatAnnotatedOptions
{
	pub base: usize,
	pub addr_base: usize,
	pub digits_per_group: usize,
	pub display_labels: bool,
}

pub struct FormatReadMemOptions{
    pub width: usize
}

fn to_str_radix(mut value: usize, radix: usize) -> String
{ panic!("STUB: not implemented") }

impl util::BitVec
{
	pub fn format_binary(
		&self,
		report: &mut diagn::Report)
		-> Vec<u8>
	{ panic!("STUB: not implemented") }

	pub fn format_binstr(&self) -> String
	{ panic!("STUB: not implemented") }

	pub fn format_hexstr(&self) -> String
	{ panic!("STUB: not implemented") }

	pub fn format_str(&self, bits_per_digit: usize) -> String
	{ panic!("STUB: not implemented") }

    pub fn format_bindump(&self) -> String
    { panic!("STUB: not implemented") }

    pub fn format_hexdump(&self) -> String
    { panic!("STUB: not implemented") }

    pub fn format_dump(
        &self,
        digit_bits: usize,
        byte_bits: usize,
        bytes_per_line: usize)
        -> String
    { panic!("STUB: not implemented") }

	pub fn format_mif(&self) -> String
	{ panic!("STUB: not implemented") }
	
	pub fn format_intelhex(&self, address_unit: usize) -> String
	{ panic!("STUB: not implemented") }

	pub fn format_list(&self, opts: &FormatListOptions) -> String
	{ panic!("STUB: not implemented") }

	pub fn format_separator(&self, radix: usize, separator: &str) -> String
	{ panic!("STUB: not implemented") }

	pub fn format_c_array(&self, radix: usize) -> String
	{ panic!("STUB: not implemented") }

	pub fn format_logisim(&self, bits_per_chunk: usize) -> String
	{ panic!("STUB: not implemented") }

	pub fn format_annotated(
		&self,
		fileserver: &dyn util::FileServer,
		options: &FormatAnnotatedOptions)
		-> String
	{ panic!("STUB: not implemented") }
	
	pub fn format_tcgame(
		&self,
		fileserver: &dyn util::FileServer,
		base: usize,
		digits_per_group: usize)
		-> String
	{ panic!("STUB: not implemented") }

    pub fn format_addrspan(&self, fileserver: &dyn util::FileServer) -> String
    { panic!("STUB: not implemented") }

    pub fn format_readmemb(&self, opts: &FormatReadMemOptions) -> String
	{ panic!("STUB: not implemented") }

    pub fn format_readmemh(&self, opts: &FormatReadMemOptions) -> String
	{ panic!("STUB: not implemented") }
}
