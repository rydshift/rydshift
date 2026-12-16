//! What the host reaches of the support, under the names the compiler gives a crate's own:
//! the probe's crate is `probe` to the host.

#[unsafe(export_name = "rydshift:probe:outcome")]
pub extern "C" fn outcome() -> u32 {
    super::support::outcome()
}

#[unsafe(export_name = "rydshift:probe:message")]
pub extern "C" fn message() -> *const u8 {
    super::support::message()
}

#[unsafe(export_name = "rydshift:probe:message_length")]
pub extern "C" fn message_length() -> usize {
    super::support::message_length()
}

#[unsafe(export_name = "rydshift:probe:location_file")]
pub extern "C" fn location_file() -> *const u8 {
    super::support::location_file()
}

#[unsafe(export_name = "rydshift:probe:location_file_length")]
pub extern "C" fn location_file_length() -> usize {
    super::support::location_file_length()
}

#[unsafe(export_name = "rydshift:probe:location_line")]
pub extern "C" fn location_line() -> u32 {
    super::support::location_line()
}

#[unsafe(export_name = "rydshift:probe:location_column")]
pub extern "C" fn location_column() -> u32 {
    super::support::location_column()
}

#[unsafe(export_name = "rydshift:probe:input")]
pub extern "C" fn input(length: usize) -> *mut u8 {
    super::support::input(length)
}

#[unsafe(export_name = "rydshift:probe:output")]
pub extern "C" fn output() -> *const u8 {
    super::support::output()
}

#[unsafe(export_name = "rydshift:probe:output_length")]
pub extern "C" fn output_length() -> usize {
    super::support::output_length()
}

#[unsafe(export_name = "rydshift:probe:write_out")]
pub extern "C" fn write_out() {
    super::support::write_out();
}

#[unsafe(export_name = "rydshift:probe:flush_out")]
pub extern "C" fn flush_out() {
    super::support::flush_out();
}

#[unsafe(export_name = "rydshift:probe:name_thread")]
pub extern "C" fn name_thread() {
    super::support::name_thread();
}

#[unsafe(export_name = "rydshift:probe:end_main_thread")]
pub extern "C" fn end_main_thread() {
    super::support::end_main_thread();
}

#[unsafe(export_name = "rydshift:probe:caller_site")]
pub extern "C" fn caller_site(line: u32, column: u32) {
    super::support::caller_site(line, column);
}

#[unsafe(export_name = "rydshift:probe:program_panic")]
pub extern "C" fn program_panic() -> u64 {
    super::support::program_panic()
}
