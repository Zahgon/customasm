
#[cfg(not(windows))]
pub fn enable_windows_ansi_support()
{ panic!("STUB: not implemented") }

#[cfg(windows)]
pub fn enable_windows_ansi_support()
{ panic!("STUB: not implemented") }