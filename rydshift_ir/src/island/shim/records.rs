//! The island's half of the codec of a struct or an enum of plain data: impls of the codec's
//! traits, written in a module of the module that declares the type, or of the root of the crate
//! that writes a linked type, generic over what that type is. A linked type only its own crate
//! can build is written and read through that crate's codec.

use super::super::classification::records::{Fields, Record, RecordParameter, RecordShape};
use super::WIRE_MODULE;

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

/// How a record is written: by reference, moved into what is written, or let go of, a copy,
/// without the program's destructors. Moved or let go of, the record's own `Drop` never runs:
/// each field is moved out of it once, and the record is never used again.
#[derive(Clone, Copy)]
enum Writing {
    Encode,
    Give,
    Forget,
}

impl Writing {
    /// The statement that writes, or lets go of, the field bound as `field`.
    fn field(self, field: &str) -> String {
        match self {
            Writing::Encode => format!("crate::{WIRE_MODULE}::Encode::encode({field}, output)?; "),
            Writing::Give => format!(
                "crate::{WIRE_MODULE}::Give::give(unsafe {{ ::core::ptr::read({field}) }}, output)?; "
            ),
            Writing::Forget => format!(
                "crate::{WIRE_MODULE}::Forget::forget(unsafe {{ ::core::ptr::read({field}) }}); "
            ),
        }
    }

    /// What the value is matched as: itself by reference, or what it holds once it is never
    /// dropped as a whole.
    fn scrutinee(self) -> &'static str {
        match self {
            Writing::Encode => "self",
            Writing::Give | Writing::Forget => "&*value",
        }
    }

    /// What binds `value`, the record never dropped as a whole.
    fn binding(self) -> &'static str {
        match self {
            Writing::Encode => "",
            Writing::Give | Writing::Forget => "let value = ::core::mem::ManuallyDrop::new(self); ",
        }
    }

    /// What ends each arm.
    fn ending(self) -> &'static str {
        match self {
            Writing::Encode | Writing::Give => "::core::result::Result::Ok(())",
            Writing::Forget => "",
        }
    }

    /// What says which variant is written, before its fields.
    fn variant(self, index: usize) -> String {
        match self {
            Writing::Encode | Writing::Give => {
                format!("crate::{WIRE_MODULE}::encode_variant({index}, output)?; ")
            }
            Writing::Forget => String::new(),
        }
    }
}

/// The statements that write each of `fields`, bound by `pattern`, in order.
fn writes(fields: &Fields, writing: Writing) -> String {
    (0..field_count(fields))
        .map(|index| writing.field(&format!("field{index}")))
        .collect()
}

/// The island's half of the codec of a struct or an enum that writes one: its fields in the
/// order they are declared, after the number of the variant for an enum. No field's type is
/// named; each is whatever the type declares, and a field that borrows is written as what it
/// borrows.
pub(super) fn record_encoding(record: &Record, shape: &RecordShape) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let (encoding, encoded, required) = generics(record, &format!("{wire}::Encode"));
    format!(
        "impl{encoding} {wire}::Encode for {encoded}{required} {{ fn encode(&self, output: &mut ::std::vec::Vec<u8>) -> ::core::result::Result<(), {wire}::TooLong> {{ {} }} }}",
        written(shape, Writing::Encode)
    )
}

/// The island's half of the codec of a struct or an enum that gives one back by value, as
/// `record_encoding` writes it, each field moved into what it writes: a field that holds an
/// `io::Error` gives the error's payload, and the record's own `Drop` never runs, as a value
/// moved runs none.
pub(super) fn record_giving(record: &Record, shape: &RecordShape) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let (giving, given, required) = generics(record, &format!("{wire}::Give"));
    format!(
        "impl{giving} {wire}::Give for {given}{required} {{ fn give(self, output: &mut ::std::vec::Vec<u8>) -> ::core::result::Result<(), {wire}::TooLong> {{ {} }} }}",
        written(shape, Writing::Give)
    )
}

/// How the island lets go of a copy of a struct or an enum the program lent it, which the
/// program drops: each field let go of the same way, and no `Drop` of the record's run.
pub(super) fn record_forgetting(record: &Record, shape: &RecordShape) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let (forgetting, forgotten, required) = generics(record, &format!("{wire}::Forget"));
    format!(
        "impl{forgetting} {wire}::Forget for {forgotten}{required} {{ fn forget(self) {{ {} }} }}",
        written(shape, Writing::Forget)
    )
}

/// `statements` as a block.
fn block(statements: &str) -> String {
    match statements.trim_end() {
        "" => "{}".to_owned(),
        statements => format!("{{ {statements} }}"),
    }
}

/// The body that writes a value of `shape`, bound as `self`, as `writing` says.
fn written(shape: &RecordShape, writing: Writing) -> String {
    let (binding, scrutinee, ending) = (writing.binding(), writing.scrutinee(), writing.ending());
    match shape {
        RecordShape::Struct(fields) => format!(
            "{binding}match {scrutinee} {{ {} => {} }}",
            pattern("Self", fields),
            block(&format!("{}{ending}", writes(fields, writing)))
        ),
        // An enum of no variants has no value to write.
        RecordShape::Enum(variants) if variants.is_empty() => match writing {
            Writing::Encode => "match *self {}".to_owned(),
            Writing::Give | Writing::Forget => "match self {}".to_owned(),
        },
        RecordShape::Enum(variants) => {
            let written: String = variants
                .iter()
                .enumerate()
                .map(|(index, (variant, fields))| {
                    format!(
                        "{} => {} ",
                        pattern(&format!("Self::{variant}"), fields),
                        block(&format!(
                            "{}{}{ending}",
                            writing.variant(index),
                            writes(fields, writing)
                        ))
                    )
                })
                .collect();
            format!("{binding}match {scrutinee} {{ {written}}}")
        }
    }
}

/// The island's half of the codec of a struct or an enum that reads one, in the order
/// `record_encoding` writes it.
pub(super) fn record_decoding(record: &Record, shape: &RecordShape) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let ok = "::core::result::Result::Ok";
    let refused =
        format!("index => ::core::result::Result::Err({wire}::Malformed::Variant(index))");
    let decode = match shape {
        RecordShape::Struct(fields) => format!("{ok}({})", construction("Self", fields)),
        RecordShape::Enum(variants) => {
            let read: String = variants
                .iter()
                .enumerate()
                .map(|(index, (variant, fields))| {
                    format!(
                        "{index} => {ok}({}), ",
                        construction(&format!("Self::{variant}"), fields)
                    )
                })
                .collect();
            format!("match {wire}::decode_variant(input)? {{ {read}{refused} }}")
        }
    };
    let (decoding, decoded, required) = generics(record, &format!("{wire}::Decode"));
    format!(
        "impl{decoding} {wire}::Decode for {decoded}{required} {{ fn decode(input: &mut {wire}::Input<'_>) -> ::core::result::Result<Self, {wire}::Malformed> {{ {decode} }} }}"
    )
}

/// The parameters of an impl of `bound` for a record's type, each type bounded by it, the type
/// at them, and what the type's declaration requires of them: nothing for a type of the crate,
/// which is generic over nothing.
fn generics(record: &Record, bound: &str) -> (String, String, String) {
    if record.parameters.is_empty() {
        return (String::new(), record.name.clone(), String::new());
    }
    let mut declared = Vec::new();
    let mut named = Vec::new();
    for parameter in &record.parameters {
        match parameter {
            RecordParameter::Type { name, sized } => {
                let relaxed = if *sized {
                    ""
                } else {
                    " + ?::core::marker::Sized"
                };
                declared.push(format!("{name}: {bound}{relaxed}"));
                named.push(name.clone());
            }
            RecordParameter::Const { name, ty } => {
                declared.push(format!("const {name}: {ty}"));
                named.push(name.clone());
            }
        }
    }
    let required = if record.bounds.is_empty() {
        String::new()
    } else {
        format!(" where {}", record.bounds.join(", "))
    };
    (
        format!("<{}>", declared.join(", ")),
        format!("{}<{}>", record.name, named.join(", ")),
        required,
    )
}

/// The pattern that binds the field numbered `index` of `fields` alone, as `field`, after
/// `path`.
fn one_field(path: &str, fields: &Fields, index: usize) -> String {
    match fields {
        Fields::Unit => path.to_owned(),
        Fields::Tuple(_) => format!("{path}({}field, ..)", "_, ".repeat(index)),
        Fields::Named(names) => names.get(index).map_or_else(
            || path.to_owned(),
            |name| format!("{path} {{ {name}: field, .. }}"),
        ),
    }
}

/// The value of `fields` after `path`, each field lent from what the export holds for it.
fn lent_construction(path: &str, fields: &Fields) -> String {
    let lent = |index: usize| format!("held.field({index})?");
    match fields {
        Fields::Unit => path.to_owned(),
        Fields::Tuple(count) => {
            let values: Vec<String> = (0..*count).map(lent).collect();
            format!("{path}({})", values.join(", "))
        }
        Fields::Named(names) => {
            let values: Vec<String> = names
                .iter()
                .enumerate()
                .map(|(index, name)| format!("{name}: {}", lent(index)))
                .collect();
            format!("{path} {{ {} }}", values.join(", "))
        }
    }
}

/// The statements that read what each of `fields` borrows into `held`, each of the type its
/// field's type holds, which a closure that binds the field by a pattern of `path` says and
/// that is never called. A pattern a value of another variant may not match leaves the type
/// to the one that does.
fn lent_reads(path: &str, fields: &Fields, refutable: bool) -> String {
    let lend = format!("crate::{WIRE_MODULE}::lend");
    (0..field_count(fields))
        .map(|index| {
            let pattern = one_field(path, fields, index);
            let bound = if refutable {
                format!(
                    "if let {pattern} = record {{ {lend}::held_of(field) }} else {{ {lend}::Held::new() }}"
                )
            } else {
                format!("let {pattern} = record; {lend}::held_of(field)")
            };
            format!("let held = held.read(input, |record: &Self| {{ {bound} }})?; ")
        })
        .collect()
}

/// The island's half of the lending of a struct or an enum that borrows: what an export holds
/// for one, the variant and what each of its fields borrows, read in the order the host writes
/// them, and the value lent from it. The type at `'static` says how what it holds is read; no
/// field's type is named.
pub(super) fn lent_codec(record: &Record, shape: &RecordShape, lifetimes: usize) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let lend = format!("{wire}::lend");
    let ok = "::core::result::Result::Ok";
    let refused =
        format!("index => ::core::result::Result::Err({wire}::Malformed::Variant(index))");
    let at = |lifetime: &str| {
        if lifetimes == 0 {
            record.name.clone()
        } else {
            format!("{}<{}>", record.name, vec![lifetime; lifetimes].join(", "))
        }
    };
    let (lent, read) = match shape {
        RecordShape::Struct(fields) => (
            format!("{ok}({})", lent_construction("Self", fields)),
            format!(
                "let held = {lend}::LentFields::new(0); {}{ok}(held)",
                lent_reads("Self", fields, false)
            ),
        ),
        RecordShape::Enum(variants) => {
            let refutable = variants.len() > 1;
            let mut lent = String::new();
            let mut read = String::new();
            for (index, (variant, fields)) in variants.iter().enumerate() {
                let path = format!("Self::{variant}");
                lent.push_str(&format!(
                    "{index} => {ok}({}), ",
                    lent_construction(&path, fields)
                ));
                read.push_str(&format!(
                    "{index} => {{ let held = {lend}::LentFields::new({index}); {}{ok}(held) }} ",
                    lent_reads(&path, fields, refutable)
                ));
            }
            (
                format!("match held.variant() {{ {lent}{refused} }}"),
                format!("match {wire}::decode_variant(input)? {{ {read}{refused} }}"),
            )
        }
    };
    format!(
        "impl<'held> {lend}::Lent<'held> for {held} {{ type Held = {lend}::LentFields<{fixed}>; fn lend(held: &'held Self::Held) -> ::core::result::Result<Self, {wire}::Malformed> {{ {lent} }} }} impl {lend}::LentRecord for {fixed} {{ fn held(input: &mut {wire}::Input<'_>) -> ::core::result::Result<{lend}::LentFields<Self>, {wire}::Malformed> {{ {read} }} }}",
        held = at("'held"),
        fixed = at("'static"),
    )
}

/// The path of the codec of the crate whose type `record` names from the root.
fn host_wire(record: &Record) -> String {
    let name = record.name.trim_start_matches("::");
    let krate = name.split("::").next().unwrap_or(name);
    format!("::{krate}::{WIRE_MODULE}")
}

/// The island's half of the codec of a linked type that only its crate can build, writing a
/// value as that crate's codec does.
pub(super) fn bridged_encoding(record: &Record) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let host = host_wire(record);
    let (encoding, encoded, required) = generics(record, &format!("{wire}::Encode"));
    format!(
        "impl{encoding} {wire}::Encode for {encoded}{required} {{ fn encode(&self, output: &mut ::std::vec::Vec<u8>) -> ::core::result::Result<(), {wire}::TooLong> {{ {host}::Encode::encode(self, output).map_err(|too_long| {wire}::TooLong(too_long.0)) }} }}"
    )
}

/// The island's half of the codec of a linked type that only its crate can build, giving a
/// value back as that crate's codec does.
pub(super) fn bridged_giving(record: &Record) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let host = host_wire(record);
    let (giving, given, required) = generics(record, &format!("{wire}::Give"));
    format!(
        "impl{giving} {wire}::Give for {given}{required} {{ fn give(self, output: &mut ::std::vec::Vec<u8>) -> ::core::result::Result<(), {wire}::TooLong> {{ {host}::Give::give(self, output).map_err(|too_long| {wire}::TooLong(too_long.0)) }} }}"
    )
}

/// How the island lets go of a copy of a linked type that only its crate can build, as that
/// crate's codec does.
pub(super) fn bridged_forgetting(record: &Record) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let host = host_wire(record);
    let (forgetting, forgotten, required) = generics(record, &format!("{wire}::Forget"));
    format!(
        "impl{forgetting} {wire}::Forget for {forgotten}{required} {{ fn forget(self) {{ {host}::Forget::forget(self) }} }}"
    )
}

/// The island's half of the codec of a linked type that only its crate can build, reading a
/// value as that crate's codec does from what is left of the input.
pub(super) fn bridged_decoding(record: &Record) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let host = host_wire(record);
    let (decoding, decoded, required) = generics(record, &format!("{wire}::Decode"));
    format!(
        "impl{decoding} {wire}::Decode for {decoded}{required} {{ fn decode(input: &mut {wire}::Input<'_>) -> ::core::result::Result<Self, {wire}::Malformed> {{ let mut bridged = {host}::Input::new(input.rest()); let value = <Self as {host}::Decode>::decode(&mut bridged).map_err(|malformed| {{ let (kind, detail) = malformed.parts(); {wire}::Malformed::from_parts(kind, detail) }})?; *input = {wire}::Input::new(bridged.rest()); ::core::result::Result::Ok(value) }} }}"
    )
}
