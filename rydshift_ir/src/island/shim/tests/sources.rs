//! What every crate with islands is compiled with: the support its exports stand on, the
//! island's half of the codec, and the exports the host reaches the support by.

use std::collections::BTreeSet;
use std::path::Path;

use super::super::{entries_module, entry_exports, support_module, wire_files, wire_module};

#[test]
fn the_support_and_the_codec_are_the_sources_the_exports_name() {
    let support = support_module();
    assert!(support.starts_with("mod __rydshift_support {\n"));
    assert!(support.contains("pub fn guarded<") && support.contains("pub fn answered<"));
    assert!(support.ends_with('}'));
    assert_eq!(wire_module(), "#[doc(hidden)] pub mod __rydshift_wire;");
    let files = wire_files(Path::new("/crate/src/lib.rs"), &BTreeSet::from([9, 12]));
    let file = |name: &str| {
        files
            .iter()
            .find(|file| file.path == Path::new("/crate/src/__rydshift_wire").join(name))
            .map(|file| file.source.as_str())
            .unwrap_or_default()
    };
    assert_eq!(files.len(), 76);
    for (name, named) in [
        ("mod.rs", "pub trait Encode"),
        ("mod.rs", "pub mod lent_values;"),
        ("lent_values.rs", "pub fn write_given("),
        ("mod.rs", "pub mod cells;"),
        ("cells.rs", "pub fn answer_cell("),
        ("cells/kinds.rs", "for RefCell<Value>"),
        ("cells/walk.rs", "pub struct Walker"),
        ("mod.rs", "pub mod homes;"),
        ("homes.rs", "pub struct Home"),
        ("shared/link.rs", "struct Link<"),
        ("shared/weak.rs", "Decode for Weak<Value>"),
        ("mod.rs", "pub mod give;"),
        ("give.rs", "pub trait Give"),
        ("mod.rs", "pub mod forget;"),
        ("forget.rs", "pub trait Forget"),
        ("mod.rs", "pub mod payload;"),
        ("payload.rs", "pub struct Payload"),
        ("mod.rs", "pub mod interned;"),
        ("interned.rs", "impl Decode for &str"),
        ("mod.rs", "pub mod proxy;"),
        ("proxy.rs", "pub struct Held"),
        ("mod.rs", "pub mod places;"),
        ("places.rs", "pub struct Place"),
        ("mod.rs", "pub mod lent_out;"),
        ("lent_out.rs", "pub struct LentOut"),
        ("mod.rs", "pub mod lend;"),
        ("lend.rs", "pub trait Lent<'held>"),
        ("mod.rs", "pub mod lent_parts;"),
        ("lent_parts.rs", "impl<'held"),
        ("mod.rs", "pub mod kept;"),
        ("kept.rs", "pub unsafe fn keep<"),
        ("mod.rs", "pub mod island_values;"),
        ("island_values.rs", "pub fn type_entry<"),
        ("mod.rs", "pub mod gathered;"),
        ("gathered.rs", "pub struct Gathered"),
        ("mod.rs", "pub trait Decode"),
        ("input.rs", "pub struct Input<"),
        ("input.rs", "pub fn finish("),
        ("mod.rs", "pub enum Fault"),
        ("mod.rs", "pub struct TooLong"),
        ("mod.rs", "Variant(u32)"),
        ("mod.rs", "pub fn encode_variant("),
        ("mod.rs", "pub fn decode_variant("),
        ("mod.rs", "pub mod format;"),
        ("mod.rs", "pub mod handle;"),
        ("format.rs", "pub struct Spec("),
        ("format.rs", "pub fn formatter<"),
        ("mod.rs", "pub mod boxed;"),
        ("boxed.rs", "impl Decode for Box<str> {"),
        ("io.rs", "impl Decode for io::Error {"),
        ("error.rs", "pub use self::host::{HostError, adopt};"),
        ("error/host.rs", "pub struct HostError {"),
        ("messages.rs", "pub fn simple_message("),
        ("mod.rs", "pub mod lend;"),
        ("lend.rs", "pub trait Lent<'held>"),
        ("mod.rs", "#[cfg(rydshift_tables)]\npub mod ordered;"),
        ("mod.rs", "pub mod wrapped;"),
        ("sequences.rs", "for LinkedList<Element>"),
        ("sequences/deque.rs", "for VecDeque<Element>"),
        ("tuples.rs", "Field8 field8 8) }"),
        ("tuples.rs", "Field11 field11 11) }"),
        ("mod.rs", "pub mod paths;"),
        ("mod.rs", "pub mod exit_code;"),
        ("exit_code.rs", "impl Decode for ExitCode {"),
        ("mod.rs", "#[cfg(rydshift_tables)]\npub mod hashed;"),
        ("hashed.rs", "impl Decode for RandomState {"),
        ("paths.rs", "impl<'held> Lent<'held> for &'held Path {"),
        (
            "ordered.rs",
            "impl<Key: Decode, Value: Decode> Decode for BTreeMap<",
        ),
        ("handle.rs", "pub struct Address("),
        ("handle/instances.rs", "pub fn give_instanced<"),
        ("handle.rs", "pub fn give<"),
        ("handle.rs", "pub fn show<"),
        ("handle.rs", "pub unsafe fn take<"),
        ("handle.rs", "pub unsafe fn borrow<"),
        ("handle.rs", "pub unsafe fn borrow_mut<"),
        ("handle.rs", "pub unsafe fn release<"),
    ] {
        assert!(file(name).contains(named), "`{name}` has no `{named}`");
    }
}

#[test]
fn what_the_host_reaches_of_the_support_is_exported_under_the_crate_s_key() {
    assert_eq!(
        entries_module("bin:tool"),
        "mod __rydshift_entries { #[unsafe(export_name = \"rydshift:bin:tool:outcome\")] pub extern \"C\" fn outcome() -> u32 { crate::__rydshift_support::outcome() } #[unsafe(export_name = \"rydshift:bin:tool:message\")] pub extern \"C\" fn message() -> *const u8 { crate::__rydshift_support::message() } #[unsafe(export_name = \"rydshift:bin:tool:message_length\")] pub extern \"C\" fn message_length() -> usize { crate::__rydshift_support::message_length() } #[unsafe(export_name = \"rydshift:bin:tool:location_file\")] pub extern \"C\" fn location_file() -> *const u8 { crate::__rydshift_support::location_file() } #[unsafe(export_name = \"rydshift:bin:tool:location_file_length\")] pub extern \"C\" fn location_file_length() -> usize { crate::__rydshift_support::location_file_length() } #[unsafe(export_name = \"rydshift:bin:tool:location_line\")] pub extern \"C\" fn location_line() -> u32 { crate::__rydshift_support::location_line() } #[unsafe(export_name = \"rydshift:bin:tool:location_column\")] pub extern \"C\" fn location_column() -> u32 { crate::__rydshift_support::location_column() } #[unsafe(export_name = \"rydshift:bin:tool:program_panic\")] pub extern \"C\" fn program_panic() -> u64 { crate::__rydshift_support::program_panic() } #[unsafe(export_name = \"rydshift:bin:tool:input\")] pub extern \"C\" fn input(length: usize) -> *mut u8 { crate::__rydshift_support::input(length) } #[unsafe(export_name = \"rydshift:bin:tool:output\")] pub extern \"C\" fn output() -> *const u8 { crate::__rydshift_support::output() } #[unsafe(export_name = \"rydshift:bin:tool:output_length\")] pub extern \"C\" fn output_length() -> usize { crate::__rydshift_support::output_length() } #[unsafe(export_name = \"rydshift:bin:tool:write_out\")] pub extern \"C\" fn write_out() -> () { crate::__rydshift_support::write_out() } #[unsafe(export_name = \"rydshift:bin:tool:flush_out\")] pub extern \"C\" fn flush_out() -> () { crate::__rydshift_support::flush_out() } #[unsafe(export_name = \"rydshift:bin:tool:name_thread\")] pub extern \"C\" fn name_thread() -> () { crate::__rydshift_support::name_thread() } #[unsafe(export_name = \"rydshift:bin:tool:end_main_thread\")] pub extern \"C\" fn end_main_thread() -> () { crate::__rydshift_support::end_main_thread() } #[unsafe(export_name = \"rydshift:bin:tool:caller_site\")] pub extern \"C\" fn caller_site(line: u32, column: u32) -> () { crate::__rydshift_support::caller_site(line, column) } #[unsafe(export_name = \"rydshift:bin:tool:error_format\")] pub extern \"C\" fn error_format() { crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::error::answer_format(input, output)) } #[unsafe(export_name = \"rydshift:bin:tool:error_source\")] pub extern \"C\" fn error_source() { crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::error::answer_source(input, output)) } #[unsafe(export_name = \"rydshift:bin:tool:error_description\")] pub extern \"C\" fn error_description() { crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::error::answer_description(input, output)) } #[unsafe(export_name = \"rydshift:bin:tool:error_cause\")] pub extern \"C\" fn error_cause() { crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::error::answer_cause(input, output)) } #[unsafe(export_name = \"rydshift:bin:tool:error_release\")] pub extern \"C\" fn error_release(address: usize) { crate::__rydshift_support::guarded(|| unsafe { crate::__rydshift_wire::error::release(crate::__rydshift_wire::handle::Address(address)) }) } #[unsafe(export_name = \"rydshift:bin:tool:cell_act\")] pub extern \"C\" fn cell_act() { crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::cells::answer_cell(input, output)) } #[unsafe(export_name = \"rydshift:bin:tool:cell_news\")] pub extern \"C\" fn cell_news() { crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::cells::answer_news(input, output)) } #[unsafe(export_name = \"rydshift:bin:tool:shared_hold\")] pub extern \"C\" fn shared_hold() { crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::shared::answer_hold(input, output)) } #[unsafe(export_name = \"rydshift:bin:tool:shared_counts\")] pub extern \"C\" fn shared_counts() { crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::shared::answer_counts(input, output)) } #[unsafe(export_name = \"rydshift:bin:tool:shared_upgrade\")] pub extern \"C\" fn shared_upgrade() { crate::__rydshift_support::answered(|input, output| crate::__rydshift_wire::shared::answer_upgrade(input, output)) } }"
    );
    assert_eq!(
        entry_exports("lib:tool"),
        [
            "rydshift:lib:tool:outcome",
            "rydshift:lib:tool:message",
            "rydshift:lib:tool:message_length",
            "rydshift:lib:tool:location_file",
            "rydshift:lib:tool:location_file_length",
            "rydshift:lib:tool:location_line",
            "rydshift:lib:tool:location_column",
            "rydshift:lib:tool:program_panic",
            "rydshift:lib:tool:input",
            "rydshift:lib:tool:output",
            "rydshift:lib:tool:output_length",
            "rydshift:lib:tool:write_out",
            "rydshift:lib:tool:flush_out",
            "rydshift:lib:tool:name_thread",
            "rydshift:lib:tool:end_main_thread",
            "rydshift:lib:tool:caller_site",
            "rydshift:lib:tool:error_format",
            "rydshift:lib:tool:error_source",
            "rydshift:lib:tool:error_description",
            "rydshift:lib:tool:error_cause",
            "rydshift:lib:tool:error_release",
            "rydshift:lib:tool:cell_act",
            "rydshift:lib:tool:cell_news",
            "rydshift:lib:tool:shared_hold",
            "rydshift:lib:tool:shared_counts",
            "rydshift:lib:tool:shared_upgrade",
        ]
    );
}
