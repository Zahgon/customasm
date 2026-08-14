pub struct CharCounter<'a>
{
	src: &'a str,
	chars: Vec<(usize, char)>,
}

impl<'a> CharCounter<'a>
{
	pub fn new(src: &'a str) -> CharCounter<'a>
	{ panic!("STUB: not implemented") }
	
	pub fn get_excerpt(
		&self,
		start: usize,
		end: usize)
		-> &str
	{ panic!("STUB: not implemented") }
	
	pub fn get_line_count(&self) -> usize
	{ panic!("STUB: not implemented") }
	
	pub fn get_line_column_at_byte_index(
		&self,
		byte_index: usize)
		-> (usize, usize)
	{ panic!("STUB: not implemented") }
	
	pub fn get_byte_range_of_line(
		&self,
		line: usize)
		-> (usize, usize)
	{ panic!("STUB: not implemented") }
}