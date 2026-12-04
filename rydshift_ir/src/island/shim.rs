//! The Rust an island is compiled with that the crate does not have: an export for each
//! island function, the codec of each struct and enum that crosses, and what those stand on.

use std::collections::BTreeMap;
use std::path::Path;

use rydshift_island::source;

use super::classification::crossing::{Access, Borrowed, Crossing, Given, Lend};
use super::classification::homes::Place;
use super::classification::homes::{Home, Safety};
use super::classification::records::{Record, RecordCodec, RecordCrossing};
use super::manifest::{Injection, SourceFile, export_name};
use crate::island::home::{DirectParam, Scalar};

/// The module the support source is written into, at the root of the crate.
const SUPPORT_MODULE: &str = "__rydshift_support";
/// The module the island's half of the byte codec is written into, at the root of the crate.
const WIRE_MODULE: &str = "__rydshift_wire";
/// The module the support's exports are written into, at the root of the crate.
const ENTRIES_MODULE: &str = "__rydshift_entries";
/// The module of what is written into a module. It is a child of the module whose items it
/// names, so it can name them whatever their visibility.
const EXPORTS_MODULE: &str = "__rydshift_exports";
/// The module of the codecs written into a module, a child of it as the exports are, which
/// names the module's types as `super::`.
const CODECS_MODULE: &str = "__rydshift_codecs";

/// What the exports stand on, as a module of the crate.
pub fn support_module() -> String {
    format!(
        "mod {SUPPORT_MODULE} {{\n{}\n#[cfg(target_family = \"wasm\")]\nmod wide_atomics {{\n{}}}\n}}",
        source::SUPPORT,
        source::WIDE_ATOMICS
    )
}

/// The island's half of the byte codec, as a module of the crate whose files are not on disk.
pub fn wire_module() -> String {
    // Public, since a crate whose codec writes a linked crate's type that only that crate can
    // build writes it through that crate's codec.
    format!("#[doc(hidden)] pub mod {WIRE_MODULE};")
}

/// The files of the codec's module, where the module tree of a crate whose root module is the
/// file `root` looks for them: beside that file, as for any module the root declares.
pub fn wire_files(root: &Path) -> Vec<SourceFile> {
    source::WIRE
        .iter()
        .map(|(name, source)| SourceFile {
            path: root.with_file_name(WIRE_MODULE).join(name),
            source: (*source).to_owned(),
        })
        .collect()
}

/// What the host reaches of the support: the name of each function, which is also the name
/// of its export after the crate's key, its parameters and what it gives back.
const ENTRIES: [(&str, &str, &str); 14] = [
    ("outcome", "", "u32"),
    ("message", "", "*const u8"),
    ("message_length", "", "usize"),
    ("location_file", "", "*const u8"),
    ("location_file_length", "", "usize"),
    ("location_line", "", "u32"),
    ("location_column", "", "u32"),
    ("input", "length: usize", "*mut u8"),
    ("output", "", "*const u8"),
    ("output_length", "", "usize"),
    ("write_out", "", "()"),
    ("flush_out", "", "()"),
    ("name_thread", "", "()"),
    ("end_main_thread", "", "()"),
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

/// A type whose values stay in the island, and the export that drops one the host lets go.
pub struct Released<'island> {
    pub export: &'island str,
    /// The name of the function that is exported, which is unique in its module.
    pub function: String,
    /// The type as its module names it.
    pub name: &'island str,
    /// How many lifetimes the type is generic over.
    pub lifetimes: usize,
    /// The export that copies a value of the type, which is `Copy`.
    pub copied: Option<Copied<'island>>,
}

/// The export that copies a value of a type that is `Copy` into a box of its own.
pub struct Copied<'island> {
    pub export: &'island str,
    /// The name of the function that is exported, which is unique in its module.
    pub function: String,
}

/// The call of the function with `arguments`, from the module of its exports.
fn call(home: &Home, arguments: &[String]) -> String {
    let call = format!("{}({})", home.function, arguments.join(", "));
    match home.safety {
        Safety::Safe => call,
        Safety::Unsafe => format!("unsafe {{ {call} }}"),
    }
}

/// A parameter of a direct export as the export declares it, and the statement that makes
/// what the function is handed of it, where that is more than the parameter.
fn direct_param(index: usize, param: DirectParam) -> (String, Option<String>) {
    let argument = format!("argument{index}");
    let (start, length) = (format!("{argument}_start"), format!("{argument}_length"));
    // A host may hand no place for no elements, and `from_raw_parts` takes only a real one.
    let borrowed = |pointer: &str, borrow: &str, made: String| {
        (
            format!("{start}: {pointer}, {length}: usize"),
            Some(format!(
                "let {argument}: {borrow} = if {length} == 0 {{ ::core::default::Default::default() }} else {{ {made} }}; "
            )),
        )
    };
    let elements = |function: &str, kept: &str| {
        format!(
            "/* SAFETY: the host hands where {length} elements it holds start, each a value of its type laid out as Rust lays it out, and {kept} until the call returns. */ unsafe {{ ::core::slice::{function}({start}, {length}) }}"
        )
    };
    match param {
        DirectParam::Scalar(scalar) => (format!("{argument}: {}", scalar.rust_name()), None),
        DirectParam::Slice(scalar) => {
            let element = scalar.rust_name();
            borrowed(
                &format!("*const {element}"),
                &format!("&[{element}]"),
                elements("from_raw_parts", "changes none of them"),
            )
        }
        DirectParam::SliceMut(scalar) => {
            let element = scalar.rust_name();
            borrowed(
                &format!("*mut {element}"),
                &format!("&mut [{element}]"),
                elements("from_raw_parts_mut", "reaches none of them otherwise"),
            )
        }
        DirectParam::Text => borrowed(
            "*const u8",
            "&str",
            format!(
                "/* SAFETY: the host hands where the {length} bytes of its text start, which are UTF-8 as its text is by construction, and changes none of them until the call returns. */ unsafe {{ ::core::str::from_utf8_unchecked(::core::slice::from_raw_parts({start}, {length})) }}"
            ),
        ),
    }
}

/// The export of a function whose values each cross as themselves, a slice as where its
/// elements are and how many.
fn direct_export(
    exported: &Exported<'_>,
    params: &[DirectParam],
    output: Option<Scalar>,
) -> String {
    let mut declared = Vec::new();
    let mut made = String::new();
    for (index, param) in params.iter().enumerate() {
        let (declaration, making) = direct_param(index, *param);
        declared.push(declaration);
        made.push_str(&making.unwrap_or_default());
    }
    let arguments: Vec<String> = (0..params.len())
        .map(|index| format!("argument{index}"))
        .collect();
    let output = output.map_or_else(String::new, |scalar| format!(" -> {}", scalar.rust_name()));
    let call = call(exported.home, &arguments);
    let body = if made.is_empty() {
        call
    } else {
        format!("{{ {made}{call} }}")
    };
    format!(
        "#[unsafe(export_name = \"{export}\")] pub extern \"C\" fn {function}({declared}){output} {{ crate::{SUPPORT_MODULE}::guarded(|| {body}) }}",
        export = exported.export,
        function = exported.function,
        declared = declared.join(", "),
    )
}

/// The statements that write `value`, which is what a function gave back or a part of it,
/// to `output` as `given` says. `depth` keeps the names of the parts of one apart.
fn give(given: &Given, value: &str, output: &str, depth: usize) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let encode = |what: &str| format!("{wire}::Encode::encode(&{what}, {output})?; ");
    // A value of either side of an option or a result, after the byte that says which.
    let side = |path: &str, tag: u8, inner: Option<&Given>| {
        let part = format!("given{depth}");
        match inner {
            Some(inner) => format!(
                "{path}({part}) => {{ {}{}}} ",
                encode(&format!("{tag}_u8")),
                // As deep as the type nests, far short of the most a `usize` counts.
                give(inner, &part, output, depth.saturating_add(1))
            ),
            None => format!("{path} => {{ {}}} ", encode(&format!("{tag}_u8"))),
        }
    };
    match given {
        Given::Encoded => encode(value),
        Given::Handle => encode(&format!("{wire}::handle::give({value})")),
        Given::Shown => encode(&format!("{wire}::handle::show({value})")),
        Given::ShownElements => encode(&format!("{wire}::handle::show_elements({value})")),
        Given::Option(inner) => format!(
            "match {value} {{ {}{}}} ",
            side("::core::option::Option::None", 0, None),
            side("::core::option::Option::Some", 1, Some(inner))
        ),
        Given::Result(success, failure) => format!(
            "match {value} {{ {}{}}} ",
            side("::core::result::Result::Ok", 0, Some(success)),
            side("::core::result::Result::Err", 1, Some(failure))
        ),
        Given::Tuple(fields) => {
            let names = (0..fields.len())
                .map(|index| format!("given{depth}_{index}"))
                .collect::<Vec<_>>();
            let written = fields
                .iter()
                .zip(&names)
                .map(|(field, name)| give(field, name, output, depth.saturating_add(1)))
                .collect::<String>();
            format!("{{ let ({},) = {value}; {written}}} ", names.join(", "))
        }
        Given::Vec(inner) => format!(
            "{wire}::give_vec({value}, {output}, |given{depth}, written{depth}| {{ {}::core::result::Result::Ok(()) }})?; ",
            give(
                inner,
                &format!("given{depth}"),
                &format!("written{depth}"),
                depth.saturating_add(1)
            )
        ),
        Given::Box(inner) => format!(
            "{{ let given{depth} = *{value}; {}}} ",
            give(
                inner,
                &format!("given{depth}"),
                output,
                depth.saturating_add(1)
            )
        ),
        Given::Array(inner) => format!(
            "for given{depth} in {value} {{ {}}} ",
            give(
                inner,
                &format!("given{depth}"),
                output,
                depth.saturating_add(1)
            )
        ),
    }
}

/// The export of a function whose values cross as bytes: it reads each argument into a
/// value it holds, hands the function those or lends them, and writes what the function
/// gives back, after whatever the function was lent to change.
fn bytes_export(exported: &Exported<'_>, params: &[Lend], output: &Given) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let mut held = String::new();
    let mut arguments = Vec::new();
    let mut changed = String::new();
    for (index, lend) in params.iter().enumerate() {
        // The type of what is read is the function's to say: the export names none, but
        // that of a handle, which is an address whatever the value is.
        let (mutable, ty) = match lend {
            Lend::Changed => ("mut ", String::new()),
            Lend::Handle(_) => ("", format!(": {wire}::handle::Address")),
            Lend::Elements(_) => ("", format!(": {wire}::handle::Elements")),
            Lend::Formatter => ("", format!(": {wire}::format::Spec")),
            Lend::Owned | Lend::Lent => ("", String::new()),
        };
        held.push_str(&format!(
            "let {mutable}held{index}{ty} = {wire}::Decode::decode(&mut input)?; "
        ));
        // What is lent is lent before the call, which it may not be: a field held as another
        // type than its own is a fault of the codec.
        if *lend == Lend::Lent {
            held.push_str(&format!(
                "let lent{index} = {wire}::lend::Lent::lend(&held{index})?; "
            ));
        }
        // What a formatter is lent writes into text the export holds, and gives back.
        if *lend == Lend::Formatter {
            held.push_str(&format!(
                "let mut written{index} = ::std::string::String::new(); let mut formatter{index} = held{index}.formatter(&mut written{index}); "
            ));
        }
        let handed =
            |function: &str| format!("unsafe {{ {wire}::handle::{function}(held{index}) }}");
        arguments.push(match lend {
            Lend::Owned => format!("held{index}"),
            Lend::Lent => format!("lent{index}"),
            Lend::Changed => format!("{wire}::lend::LentMut::lend(&mut held{index})"),
            Lend::Handle(Access::Moved) => handed("take"),
            // A copy is read out of the box, which the host keeps.
            Lend::Handle(Access::Copied) => format!("*{}", handed("borrow")),
            Lend::Handle(Access::Shared) => handed("borrow"),
            Lend::Handle(Access::Mutable) => handed("borrow_mut"),
            Lend::Elements(Borrowed::Shared) => handed("borrow_elements"),
            Lend::Elements(Borrowed::Mutable) => handed("borrow_elements_mut"),
            Lend::Formatter => format!("&mut formatter{index}"),
        });
        match lend {
            Lend::Changed => {
                changed.push_str(&format!("{wire}::Encode::encode(&held{index}, output)?; "));
            }
            // What was written is text: the buffer it was written into is the island's own.
            Lend::Formatter => {
                changed.push_str(&format!(
                    "{wire}::Encode::encode(written{index}.as_str(), output)?; "
                ));
            }
            Lend::Owned | Lend::Lent | Lend::Handle(_) | Lend::Elements(_) => {}
        }
    }
    let call = call(exported.home, &arguments);
    let run = if changed.is_empty() {
        format!(
            "let answer = {call}; {}",
            give(output, "answer", "output", 0)
        )
    } else {
        // What the function changed is written first, and whether or not the function
        // returned: a panic leaves it changed too. The answer may borrow from what was
        // lent, so it is written out inside the call, before that is read again.
        format!(
            "let outcome = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| -> ::core::result::Result<::std::vec::Vec<u8>, {wire}::TooLong> {{ let answer = {call}; let mut written = ::std::vec::Vec::new(); {}::core::result::Result::Ok(written) }})); {changed}match outcome {{ ::core::result::Result::Ok(written) => output.extend(written?), ::core::result::Result::Err(panic) => ::std::panic::resume_unwind(panic) }} ",
            give(output, "answer", "&mut written", 0)
        )
    };
    format!(
        "#[unsafe(export_name = \"{export}\")] pub extern \"C\" fn {function}() {{ crate::{SUPPORT_MODULE}::answered(|input, output| {{ let mut input = {wire}::Input::new(input); {held}input.finish()?; {run}::core::result::Result::<(), {wire}::Fault>::Ok(()) }}) }}",
        export = exported.export,
        function = exported.function,
    )
}

/// The export that drops a value of the type `released` names, which the host held by a
/// handle and lets go. A destructor that panics unwinds inside the island, like any.
fn release_export(released: &Released<'_>) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    // A lifetime is elided, not left out: a crate may deny paths that hide one.
    let lifetimes = if released.lifetimes == 0 {
        String::new()
    } else {
        format!("<{}>", vec!["'_"; released.lifetimes].join(", "))
    };
    let release = format!(
        "#[unsafe(export_name = \"{export}\")] pub extern \"C\" fn {function}(address: usize) {{ crate::{SUPPORT_MODULE}::guarded(|| unsafe {{ {wire}::handle::release::<super::{name}{lifetimes}>({wire}::handle::Address(address)) }}) }}",
        export = released.export,
        function = released.function,
        name = released.name,
    );
    let Some(copied) = &released.copied else {
        return release;
    };
    // A copy is the value's bytes in a box of their own; making one runs nothing that panics.
    format!(
        "{release} #[unsafe(export_name = \"{export}\")] pub extern \"C\" fn {function}(address: usize) -> usize {{ crate::{SUPPORT_MODULE}::guarded(|| unsafe {{ {wire}::handle::give(*{wire}::handle::borrow::<super::{name}{lifetimes}>({wire}::handle::Address(address))) }}.0) }}",
        export = copied.export,
        function = copied.function,
        name = released.name,
    )
}

/// What is written into one module for its island functions and its types that stay in the
/// island: the exports of those functions, and the exports that drop values of those types. It
/// is one line, so that it can be written before the module's closing brace without moving
/// anything to another line.
pub fn exports_module(functions: &[Exported<'_>], released: &[Released<'_>]) -> String {
    // An impl names its type and its trait as its module does, and so does the export of a
    // method of it: everything the module can name is named here the same way.
    let mut source = format!("mod {EXPORTS_MODULE} {{ use super::*; ");
    for exported in functions {
        source.push_str(&match exported.crossing {
            Crossing::Direct { params, output } => direct_export(exported, params, *output),
            Crossing::Bytes { params, output } => bytes_export(exported, params, output),
        });
        source.push(' ');
    }
    for type_released in released {
        source.push_str(&release_export(type_released));
        source.push(' ');
    }
    source.push('}');
    source
}

/// The codecs of the structs and enums written into one module, in one line as the exports
/// are: each half its type crosses by.
pub fn codecs_module(records: &[&Record]) -> String {
    let mut source = format!("mod {CODECS_MODULE} {{ ");
    for record in records {
        let gives = record.crossing().ways().gives();
        let lends = record.crossing().ways().lends();
        match &record.codec {
            RecordCodec::Fields {
                shape,
                crossing: RecordCrossing::Bytes { .. },
            } => {
                if gives {
                    source.push_str(&record_encoding(record, shape));
                    source.push(' ');
                }
                if lends {
                    source.push_str(&record_decoding(record, shape));
                }
            }
            RecordCodec::Fields {
                shape,
                crossing: RecordCrossing::Borrowing { lifetimes, .. },
            } => {
                if gives {
                    source.push_str(&record_encoding(record, shape));
                    source.push(' ');
                }
                if lends {
                    source.push_str(&lent_codec(record, shape, *lifetimes));
                }
            }
            RecordCodec::Bridged { .. } => {
                if gives {
                    source.push_str(&bridged_encoding(record));
                    source.push(' ');
                }
                if lends {
                    source.push_str(&bridged_decoding(record));
                }
            }
        }
        source.push(' ');
    }
    source.push('}');
    source
}

/// What `records` write into the crate they are written into: the codecs of each module's.
pub fn record_injections<'record>(
    records: impl IntoIterator<Item = &'record Record>,
) -> Vec<Injection> {
    let mut modules: BTreeMap<&Place, Vec<&Record>> = BTreeMap::new();
    for record in records {
        modules.entry(&record.place).or_default().push(record);
    }
    modules
        .into_iter()
        .map(|(place, records)| Injection {
            file: place.file.clone(),
            position: place.position,
            source: codecs_module(&records),
        })
        .collect()
}

mod records;
#[cfg(test)]
mod tests;

use records::{bridged_decoding, bridged_encoding, lent_codec, record_decoding, record_encoding};
