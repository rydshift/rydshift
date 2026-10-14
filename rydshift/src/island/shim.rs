//! The Rust an island is compiled with that the crate does not have: an export for each
//! island function, the codec of each struct and enum that crosses, and what those stand on.

use super::classification::{Crossing, Fields, Home, Lend, Record, RecordShape, Safety};
use super::manifest::export_name;
use crate::ir::island::Scalar;

/// The module the support source is written into, at the root of the crate.
const SUPPORT_MODULE: &str = "__rydshift_support";
/// The module the island's half of the byte codec is written into, at the root of the crate.
const WIRE_MODULE: &str = "__rydshift_wire";
/// The module the support's exports are written into, at the root of the crate.
const ENTRIES_MODULE: &str = "__rydshift_entries";
/// The module of what is written into a module. It is a child of the module whose items it
/// names, so it can name them whatever their visibility.
const EXPORTS_MODULE: &str = "__rydshift_exports";

const SUPPORT_SOURCE: &str = include_str!("../../../mirror/island/src/support.rs");
const WIRE_SOURCE: &str = include_str!("../../../mirror/island/src/wire.rs");

/// What the exports stand on, as a module of the crate.
pub fn support_module() -> String {
    format!("mod {SUPPORT_MODULE} {{\n{SUPPORT_SOURCE}}}")
}

/// The island's half of the byte codec, as a module of the crate.
pub fn wire_module() -> String {
    format!("mod {WIRE_MODULE} {{\n{WIRE_SOURCE}}}")
}

/// What the host reaches of the support: the name of each function, which is also the name
/// of its export after the crate's key, its parameters and what it gives back.
const ENTRIES: [(&str, &str, &str); 6] = [
    ("outcome", "", "u32"),
    ("message", "", "*const u8"),
    ("message_length", "", "usize"),
    ("input", "length: usize", "*mut u8"),
    ("output", "", "*const u8"),
    ("output_length", "", "usize"),
];

/// The exports of the support of the crate that the island of a program knows as `key`.
pub fn entry_exports(key: &str) -> Vec<String> {
    ENTRIES
        .iter()
        .map(|(name, _, _)| export_name(key, name))
        .collect()
}

/// The support as the host reaches it, under names that are the crate's own. A program's
/// island holds the support of each of its crates that has island functions, and each is
/// reached by its own names.
pub fn entries_module(key: &str) -> String {
    let mut source = format!("mod {ENTRIES_MODULE} {{ ");
    for (name, params, output) in ENTRIES {
        let arguments = params.split(':').next().unwrap_or_default();
        source.push_str(&format!(
            "#[unsafe(export_name = \"{export}\")] pub extern \"C\" fn {name}({params}) -> {output} {{ crate::{SUPPORT_MODULE}::{name}({arguments}) }} ",
            export = export_name(key, name),
        ));
    }
    source.push('}');
    source
}

/// An island function as its export is written.
pub struct Exported<'island> {
    /// The name of the export.
    pub export: &'island str,
    /// The name of the function that is exported, which is unique in its module.
    pub function: String,
    pub crossing: &'island Crossing,
    pub home: &'island Home,
}

/// The call of the function with `arguments`, from the module of its exports.
fn call(home: &Home, arguments: &[String]) -> String {
    let call = format!("{}({})", home.function, arguments.join(", "));
    match home.safety {
        Safety::Safe => call,
        Safety::Unsafe => format!("unsafe {{ {call} }}"),
    }
}

/// The export of a function whose values each cross as themselves.
fn direct_export(exported: &Exported<'_>, params: &[Scalar], output: Option<Scalar>) -> String {
    let declared: Vec<String> = params
        .iter()
        .enumerate()
        .map(|(index, scalar)| format!("argument{index}: {}", scalar.rust_name()))
        .collect();
    let arguments: Vec<String> = (0..params.len())
        .map(|index| format!("argument{index}"))
        .collect();
    let output = output.map_or_else(String::new, |scalar| format!(" -> {}", scalar.rust_name()));
    format!(
        "#[unsafe(export_name = \"{export}\")] pub extern \"C\" fn {function}({declared}){output} {{ crate::{SUPPORT_MODULE}::guarded(|| {call}) }}",
        export = exported.export,
        function = exported.function,
        declared = declared.join(", "),
        call = call(exported.home, &arguments),
    )
}

/// The export of a function whose values cross as bytes: it reads each argument into a
/// value it holds, hands the function those or lends them, and writes what the function
/// gives back, after whatever the function was lent to change.
fn bytes_export(exported: &Exported<'_>, params: &[Lend]) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let mut held = String::new();
    let mut arguments = Vec::new();
    let mut changed = String::new();
    for (index, lend) in params.iter().enumerate() {
        // The type of what is read is the function's to say: the export names none.
        let mutable = if *lend == Lend::Changed { "mut " } else { "" };
        held.push_str(&format!(
            "let {mutable}held{index} = {wire}::Decode::decode(&mut input)?; "
        ));
        arguments.push(match lend {
            Lend::Owned => format!("held{index}"),
            Lend::Lent => format!("{wire}::Lent::lend(&held{index})"),
            Lend::Changed => format!("{wire}::LentMut::lend(&mut held{index})"),
        });
        if *lend == Lend::Changed {
            changed.push_str(&format!("{wire}::Encode::encode(&held{index}, output)?; "));
        }
    }
    let call = call(exported.home, &arguments);
    let run = if changed.is_empty() {
        format!("let answer = {call}; {wire}::Encode::encode(&answer, output)?; ")
    } else {
        // What the function changed is written first, and whether or not the function
        // returned: a panic leaves it changed too. The answer may borrow from what was
        // lent, so it is written out inside the call, before that is read again.
        format!(
            "let outcome = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {{ let answer = {call}; let mut written = ::std::vec::Vec::new(); {wire}::Encode::encode(&answer, &mut written).map(|()| written) }})); {changed}match outcome {{ ::core::result::Result::Ok(written) => output.extend(written?), ::core::result::Result::Err(panic) => ::std::panic::resume_unwind(panic) }} "
        )
    };
    format!(
        "#[unsafe(export_name = \"{export}\")] pub extern \"C\" fn {function}() {{ crate::{SUPPORT_MODULE}::answered(|input, output| {{ let mut input = {wire}::Input::new(input); {held}input.finish()?; {run}::core::result::Result::<(), {wire}::Fault>::Ok(()) }}) }}",
        export = exported.export,
        function = exported.function,
    )
}

/// The pattern that takes `fields` apart as `field0`, `field1` and so on, after `path`.
fn pattern(path: &str, fields: &Fields) -> String {
    match fields {
        Fields::Unit => path.to_owned(),
        Fields::Tuple(count) => {
            let bound: Vec<String> = (0..*count).map(|index| format!("field{index}")).collect();
            format!("{path}({})", bound.join(", "))
        }
        Fields::Named(names) => {
            let bound: Vec<String> = names
                .iter()
                .enumerate()
                .map(|(index, name)| format!("{name}: field{index}"))
                .collect();
            format!("{path} {{ {} }}", bound.join(", "))
        }
    }
}

/// The value of `fields` after `path`, each field read from the input in order.
fn construction(path: &str, fields: &Fields) -> String {
    let read = format!("crate::{WIRE_MODULE}::Decode::decode(input)?");
    match fields {
        Fields::Unit => path.to_owned(),
        Fields::Tuple(count) => {
            let values: Vec<&str> = (0..*count).map(|_| read.as_str()).collect();
            format!("{path}({})", values.join(", "))
        }
        Fields::Named(names) => {
            let values: Vec<String> = names.iter().map(|name| format!("{name}: {read}")).collect();
            format!("{path} {{ {} }}", values.join(", "))
        }
    }
}

fn field_count(fields: &Fields) -> usize {
    match fields {
        Fields::Unit => 0,
        Fields::Tuple(count) => *count,
        Fields::Named(names) => names.len(),
    }
}

/// The statements that write each of `fields`, bound by `pattern`, in order.
fn writes(fields: &Fields) -> String {
    (0..field_count(fields))
        .map(|index| format!("crate::{WIRE_MODULE}::Encode::encode(field{index}, output)?; "))
        .collect()
}

/// The island's half of the codec of a struct or an enum: its fields in the order they are
/// declared, after the number of the variant for an enum. No field's type is named; each is
/// whatever the type declares.
fn record_codec(record: &Record) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let name = &record.name;
    let ok = "::core::result::Result::Ok";
    let (encode, decode) = match &record.shape {
        RecordShape::Struct(fields) => (
            format!(
                "match self {{ {} => {{ {}{ok}(()) }} }}",
                pattern("Self", fields),
                writes(fields)
            ),
            format!("{ok}({})", construction("Self", fields)),
        ),
        // An enum of no variants has no value to write.
        RecordShape::Enum(variants) if variants.is_empty() => (
            "match *self {}".to_owned(),
            format!(
                "match {wire}::decode_variant(input)? {{ index => ::core::result::Result::Err({wire}::Malformed::Variant(index)) }}"
            ),
        ),
        RecordShape::Enum(variants) => {
            let mut written = String::new();
            let mut read = String::new();
            for (index, (variant, fields)) in variants.iter().enumerate() {
                let path = format!("Self::{variant}");
                written.push_str(&format!(
                    "{} => {{ {wire}::encode_variant({index}, output)?; {}{ok}(()) }} ",
                    pattern(&path, fields),
                    writes(fields)
                ));
                read.push_str(&format!(
                    "{index} => {ok}({}), ",
                    construction(&path, fields)
                ));
            }
            (
                format!("match self {{ {written}}}"),
                format!(
                    "match {wire}::decode_variant(input)? {{ {read}index => ::core::result::Result::Err({wire}::Malformed::Variant(index)) }}"
                ),
            )
        }
    };
    format!(
        "impl {wire}::Encode for super::{name} {{ fn encode(&self, output: &mut ::std::vec::Vec<u8>) -> ::core::result::Result<(), {wire}::TooLong> {{ {encode} }} }} impl {wire}::Decode for super::{name} {{ fn decode(input: &mut {wire}::Input<'_>) -> ::core::result::Result<Self, {wire}::Malformed> {{ {decode} }} }}"
    )
}

/// What is written into one module: the exports of its island functions and the codecs of
/// its structs and enums that cross. It is one line, so that it can be written before the
/// module's closing brace without moving anything to another line.
pub fn exports_module(functions: &[Exported<'_>], records: &[&Record]) -> String {
    // An impl names its type and its trait as its module does, and so does the export of a
    // method of it: everything the module can name is named here the same way.
    let mut source = format!("mod {EXPORTS_MODULE} {{ use super::*; ");
    for exported in functions {
        source.push_str(&match exported.crossing {
            Crossing::Direct { params, output } => direct_export(exported, params, *output),
            Crossing::Bytes { params } => bytes_export(exported, params),
        });
        source.push(' ');
    }
    for record in records {
        source.push_str(&record_codec(record));
        source.push(' ');
    }
    source.push('}');
    source
}

#[cfg(test)]
mod tests;
