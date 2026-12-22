//! The island's half of the codec of a struct or an enum of plain data: impls of the codec's
//! traits, written in a module of the module that declares the type, or of the root of the crate
//! that writes a linked type, generic over what that type is.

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

/// The value of `fields` after `path`, each field read from the input in order, by what `read`
/// gives for its place.
fn construction(path: &str, fields: &Fields, read: impl Fn(usize) -> String) -> String {
    match fields {
        Fields::Unit => path.to_owned(),
        Fields::Tuple(count) => {
            let values: Vec<String> = (0..*count).map(read).collect();
            format!("{path}({})", values.join(", "))
        }
        Fields::Named(names) => {
            let values: Vec<String> = names
                .iter()
                .enumerate()
                .map(|(index, name)| format!("{name}: {}", read(index)))
                .collect();
            format!("{path} {{ {} }}", values.join(", "))
        }
    }
}

pub(super) fn field_count(fields: &Fields) -> usize {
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
pub(super) enum Writing {
    Encode,
    Give,
    Forget,
    Walk,
}

impl Writing {
    /// The statement that writes, or lets go of, the field bound as `field`.
    fn field(self, field: &str) -> String {
        match self {
            Writing::Encode => format!("crate::{WIRE_MODULE}::Encode::encode({field}, output)?; "),
            Writing::Give => format!(
                "crate::{WIRE_MODULE}::Give::give(unsafe {{ crate::__rydshift_extern_core::ptr::read({field}) }}, output)?; "
            ),
            Writing::Forget => format!(
                "crate::{WIRE_MODULE}::Forget::forget(unsafe {{ crate::__rydshift_extern_core::ptr::read({field}) }}); "
            ),
            Writing::Walk => format!("walker.visit({field}); "),
        }
    }

    /// What the value is matched as: itself by reference, or what it holds once it is never
    /// dropped as a whole.
    fn scrutinee(self) -> &'static str {
        match self {
            Writing::Encode | Writing::Walk => "self",
            Writing::Give | Writing::Forget => "&*value",
        }
    }

    /// What binds `value`, the record never dropped as a whole.
    fn binding(self) -> &'static str {
        match self {
            Writing::Encode | Writing::Walk => "",
            Writing::Give | Writing::Forget => {
                "let value = crate::__rydshift_extern_core::mem::ManuallyDrop::new(self); "
            }
        }
    }

    /// What ends each arm.
    fn ending(self) -> &'static str {
        match self {
            Writing::Encode | Writing::Give => {
                "crate::__rydshift_extern_core::result::Result::Ok(())"
            }
            Writing::Forget | Writing::Walk => "",
        }
    }

    /// What says which variant is written, before its fields.
    fn variant(self, index: usize) -> String {
        match self {
            Writing::Encode | Writing::Give => {
                format!("crate::{WIRE_MODULE}::encode_variant({index}, output)?; ")
            }
            Writing::Forget | Writing::Walk => String::new(),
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
        "impl{encoding} {wire}::Encode for {encoded}{required} {{ fn encode(&self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), {wire}::TooLong> {{ {} }} }}",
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
        "impl{giving} {wire}::Give for {given}{required} {{ fn give(self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), {wire}::TooLong> {{ {} }} }}",
        written(shape, Writing::Give)
    )
}

/// The island's half of the codec of a struct or an enum that borrows and is given back: written
/// as `record_encoding` writes one, over each of its lifetimes, and given as `record_giving`
/// does, what it borrows as it is written.
pub(super) fn borrowing_giving(record: &Record, shape: &RecordShape, lifetimes: usize) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let (generics, ty, required) =
        borrowing_generics(record, lifetimes, &format!("{wire}::Encode + {wire}::Give"));
    format!(
        "impl{generics} {wire}::Encode for {ty}{required} {{ fn encode(&self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), {wire}::TooLong> {{ {} }} }} impl{generics} {wire}::Give for {ty}{required} {{ fn give(self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), {wire}::TooLong> {{ {} }} }}",
        written(shape, Writing::Encode),
        written(shape, Writing::Give)
    )
}

/// The parameters of an impl of `bound` for a record that borrows, its type at them, and what
/// they require: one generic over lifetimes alone names them afresh, as its writer elides them,
/// and one generic over types as it declares them, beside its types.
fn borrowing_generics(record: &Record, lifetimes: usize, bound: &str) -> (String, String, String) {
    if !record.parameters.is_empty() {
        return generics(record, bound);
    }
    let declared: Vec<String> = (0..lifetimes)
        .map(|index| format!("'__rydshiftr{index}"))
        .collect();
    if declared.is_empty() {
        return (String::new(), record.name.clone(), String::new());
    }
    let generics = format!("<{}>", declared.join(", "));
    (
        generics.clone(),
        format!("{}{generics}", record.name),
        String::new(),
    )
}

/// The island's half of the codec of a struct or an enum that borrows and that a cell holds,
/// which reads it whole: each reference in it to what the island keeps for the rest of the run,
/// as a cell holds one.
pub(super) fn borrowing_decoding(record: &Record, shape: &RecordShape, lifetimes: usize) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let (decoding, decoded, required) =
        borrowing_generics(record, lifetimes, &format!("{wire}::Decode"));
    format!(
        "impl{decoding} {wire}::Decode for {decoded}{required} {{ fn decode(input: &mut {wire}::Input<'_>) -> crate::__rydshift_extern_core::result::Result<Self, {wire}::Malformed> {{ {} }} }}",
        read(shape, &|_, _| format!("{wire}::Decode::decode(input)?"))
    )
}

/// How the island lets go of a copy of a struct or an enum the program lent it, which the
/// program drops: each field let go of the same way, and no `Drop` of the record's run.
pub(super) fn record_forgetting(record: &Record, shape: &RecordShape) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let (forgetting, forgotten, required) = generics(record, &format!("{wire}::Forget"));
    format!(
        "impl{forgetting} {wire}::Forget for {forgotten}{required} {{ {} }}",
        forgetting_body(shape)
    )
}

/// The methods of a record's `Forget`: each field let go of, and each visited where it is.
pub(super) fn forgetting_body(shape: &RecordShape) -> String {
    format!(
        "fn forget(self) {{ {} }} fn walk(&self, walker: &mut crate::{WIRE_MODULE}::cells::Walker) {{ let _ = &walker; {} }}",
        written(shape, Writing::Forget),
        written(shape, Writing::Walk)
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
pub(super) fn written(shape: &RecordShape, writing: Writing) -> String {
    let (binding, scrutinee, ending) = (writing.binding(), writing.scrutinee(), writing.ending());
    match shape {
        RecordShape::Struct(fields) => format!(
            "{binding}match {scrutinee} {{ {} => {} }}",
            pattern("Self", fields),
            block(&format!("{}{ending}", writes(fields, writing)))
        ),
        // An enum of no variants has no value to write.
        RecordShape::Enum(variants) if variants.is_empty() => match writing {
            Writing::Encode | Writing::Walk => "match *self {}".to_owned(),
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
    let (decoding, decoded, required) = generics(record, &format!("{wire}::Decode"));
    format!(
        "impl{decoding} {wire}::Decode for {decoded}{required} {{ fn decode(input: &mut {wire}::Input<'_>) -> crate::__rydshift_extern_core::result::Result<Self, {wire}::Malformed> {{ {} }} }}",
        read(shape, &|_, _| format!("{wire}::Decode::decode(input)?"))
    )
}

/// The body that reads a value of `shape` from `input`, each field by the expression `field` gives
/// for the place of its variant and its own.
pub(super) fn read(shape: &RecordShape, field: &dyn Fn(usize, usize) -> String) -> String {
    let ok = "crate::__rydshift_extern_core::result::Result::Ok";
    let wire = format!("crate::{WIRE_MODULE}");
    match shape {
        RecordShape::Struct(fields) => {
            format!(
                "{ok}({})",
                construction("Self", fields, |index| field(0, index))
            )
        }
        RecordShape::Enum(variants) => {
            let read: String = variants
                .iter()
                .enumerate()
                .map(|(index, (variant, fields))| {
                    format!(
                        "{index} => {ok}({}), ",
                        construction(&format!("Self::{variant}"), fields, |place| {
                            field(index, place)
                        })
                    )
                })
                .collect();
            format!(
                "match {wire}::decode_variant(input)? {{ {read}index => crate::__rydshift_extern_core::result::Result::Err({wire}::Malformed::Variant(index)) }}"
            )
        }
    }
}

/// The parameters of an impl of `bound` for a record's type, each type a field reads bounded by
/// it, and each lifetime as declared, the type at them, and what the type's declaration requires
/// of them, with `bound` for each type its fields cross through: nothing for a type generic over
/// nothing. A type only a marker or such a type names is bounded by nothing of the codec's.
pub(super) fn generics(record: &Record, bound: &str) -> (String, String, String) {
    if record.parameters.is_empty() {
        return (String::new(), record.name.clone(), String::new());
    }
    let mut declared = Vec::new();
    let mut named = Vec::new();
    for parameter in &record.parameters {
        match parameter {
            RecordParameter::Type { name, sized, read } => {
                let codec = if *read && !bound.is_empty() {
                    let bound = if *sized {
                        bound.to_owned()
                    } else {
                        borrowed_bound(bound)
                    };
                    if bound.is_empty() {
                        String::new()
                    } else {
                        format!(" + {bound}")
                    }
                } else {
                    String::new()
                };
                let bounds = format!("{codec}{}", relaxed(*sized));
                declared.push(match bounds.strip_prefix(" + ") {
                    Some(bounds) => format!("{name}: {bounds}"),
                    None => name.clone(),
                });
                named.push(name.clone());
            }
            RecordParameter::Const { name, ty } => {
                declared.push(format!("const {name}: {ty}"));
                named.push(name.clone());
            }
            RecordParameter::Lifetime { name } => {
                declared.push(name.clone());
                named.push(name.clone());
            }
        }
    }
    let through = record.through.iter().map(|ty| format!("{ty}: {bound}"));
    let required: Vec<String> = record.bounds.iter().cloned().chain(through).collect();
    let required = if required.is_empty() {
        String::new()
    } else {
        format!(" where {}", required.join(", "))
    };
    (
        format!("<{}>", declared.join(", ")),
        format!("{}<{}>", record.name, named.join(", ")),
        required,
    )
}

/// What `bound` asks of a type parameter that is not `Sized`, which a record holds behind a
/// borrow alone: a borrow is given as what it borrows encodes, and let go of with nothing.
fn borrowed_bound(bound: &str) -> String {
    let mut kept: Vec<String> = Vec::new();
    for part in bound.split(" + ") {
        let part = match part.strip_suffix("::Give") {
            Some(path) => format!("{path}::Encode"),
            None if part.ends_with("::Forget") => continue,
            None => part.to_owned(),
        };
        if !kept.contains(&part) {
            kept.push(part);
        }
    }
    kept.join(" + ")
}

/// What a type parameter declared `sized` or not adds to its bounds.
pub(super) fn relaxed(sized: bool) -> &'static str {
    if sized {
        ""
    } else {
        " + ?crate::__rydshift_extern_core::marker::Sized"
    }
}
