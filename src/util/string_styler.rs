const STYLE_DEFAULT: &'static str = "\u{001b}[0m";
const STYLE_GRAY:    &'static str = "\u{001b}[90m";
const STYLE_RED:     &'static str = "\u{001b}[91m";
const STYLE_YELLOW:  &'static str = "\u{001b}[93m";
const STYLE_CYAN:    &'static str = "\u{001b}[96m";
const STYLE_WHITE:   &'static str = "\u{001b}[97m";
const STYLE_BOLD:    &'static str = "\u{001b}[1m";

pub struct StringStyler
{
    pub result: String,
    pub use_colors: bool,
}

impl StringStyler
{
    pub fn new(
        use_colors: bool)
        -> StringStyler
    { panic!("STUB: not implemented") }

    pub fn add(
        &mut self,
        string: &str)
    { panic!("STUB: not implemented") }

    pub fn add_char(
        &mut self,
        ch: char)
    { panic!("STUB: not implemented") }

    pub fn addln(
        &mut self,
        string: &str)
    { panic!("STUB: not implemented") }
	
	pub fn indent(
		&mut self,
		indent: usize)
	{ panic!("STUB: not implemented") }

    pub fn add_styled(
        &mut self,
        string: &str,
        pattern: &str,
        fn_start: &mut dyn FnMut(&mut StringStyler),
        fn_end: &mut dyn FnMut(&mut StringStyler))
    { panic!("STUB: not implemented") }

    pub fn add_style(
        &mut self,
        style: &str)
    { panic!("STUB: not implemented") }

    pub fn reset(&mut self)
    { panic!("STUB: not implemented") }

    pub fn gray(&mut self)
    { panic!("STUB: not implemented") }

    pub fn white(&mut self)
    { panic!("STUB: not implemented") }

    pub fn red(&mut self)
    { panic!("STUB: not implemented") }

    pub fn yellow(&mut self)
    { panic!("STUB: not implemented") }

    pub fn cyan(&mut self)
    { panic!("STUB: not implemented") }

    pub fn bold(&mut self)
    { panic!("STUB: not implemented") }
}