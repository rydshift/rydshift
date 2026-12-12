//! The island's half of the codec of a struct or an enum of plain data: impls of the codec's
//! traits, written in a module of the module that declares the type, or of the root of the crate
//! that writes a linked type, generic over what that type is.

use super::super::classification::records::{Fields, Keyed, Record, RecordParameter, RecordShape};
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
    let (encoding, encoded, required) = generics(record, &format!("{wire}::Encode"), UNKEYED);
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
    let encoded = format!(" + {wire}::Encode");
    let (giving, given, required) = generics(
        record,
        &format!("{wire}::Give"),
        KeyBounds::written(&encoded),
    );
    format!(
        "impl{giving} {wire}::Give for {given}{required} {{ fn give(self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), {wire}::TooLong> {{ {} }} }}",
        written(shape, Writing::Give)
    )
}

/// The island's half of the codec of a struct or an enum that borrows and is given back: written
/// as `record_encoding` writes one, over each of its lifetimes, and given as it is written, as
/// what it borrows holds no value the island keeps.
pub(super) fn borrowing_giving(record: &Record, shape: &RecordShape, lifetimes: usize) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    // One generic over types names its lifetimes as it declares them, beside its types.
    let (generics, ty, required) = if record.parameters.is_empty() {
        let declared: Vec<String> = (0..lifetimes)
            .map(|index| format!("'__rydshiftr{index}"))
            .collect();
        if declared.is_empty() {
            (String::new(), record.name.clone(), String::new())
        } else {
            let generics = format!("<{}>", declared.join(", "));
            (
                generics.clone(),
                format!("{}{generics}", record.name),
                String::new(),
            )
        }
    } else {
        generics(record, &format!("{wire}::Encode"), UNKEYED)
    };
    format!(
        "impl{generics} {wire}::Encode for {ty}{required} {{ fn encode(&self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), {wire}::TooLong> {{ {} }} }} impl{generics} {wire}::Give for {ty}{required} {{ fn give(self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), {wire}::TooLong> {{ {wire}::Encode::encode(&self, output) }} }}",
        written(shape, Writing::Encode)
    )
}

/// How the island lets go of a copy of a struct or an enum the program lent it, which the
/// program drops: each field let go of the same way, and no `Drop` of the record's run.
pub(super) fn record_forgetting(record: &Record, shape: &RecordShape) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let (forgetting, forgotten, required) = generics(record, &format!("{wire}::Forget"), UNKEYED);
    format!(
        "impl{forgetting} {wire}::Forget for {forgotten}{required} {{ fn forget(self) {{ {} }} }}",
        written(shape, Writing::Forget)
    )
}

/// How an export lends a struct or an enum that owns what it holds beside a borrow, behind a
/// shared reference: as the copy it reads, moved into what it lends. What its own impls require is
/// read and let go of through the traits of `codec`, the codec they require it of.
pub(super) fn owned_lending(record: &Record, codec: &str) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let (declared, named, required) = generics(
        record,
        &format!("{codec}::Decode + {codec}::Forget"),
        READ_KEYS,
    );
    let declared = match declared.strip_prefix('<') {
        Some(rest) => format!("<'held, {rest}"),
        None => "<'held>".to_owned(),
    };
    format!(
        "impl{declared} {wire}::lend::Lent<'held> for {named}{required} {{ type Held = {wire}::taken::Taken<Self>; fn lend(held: &'held Self::Held) -> crate::__rydshift_extern_core::result::Result<Self, {wire}::Malformed> {{ held.take() }} }}"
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
    let ok = "crate::__rydshift_extern_core::result::Result::Ok";
    let refused = format!(
        "index => crate::__rydshift_extern_core::result::Result::Err({wire}::Malformed::Variant(index))"
    );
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
    let (decoding, decoded, required) = generics(record, &format!("{wire}::Decode"), READ_KEYS);
    format!(
        "impl{decoding} {wire}::Decode for {decoded}{required} {{ fn decode(input: &mut {wire}::Input<'_>) -> crate::__rydshift_extern_core::result::Result<Self, {wire}::Malformed> {{ {decode} }} }}"
    )
}

/// What a type in the keys of a collection is bounded by beside an impl's trait, by the kind of
/// collection, as the collection's own impl requires.
#[derive(Clone, Copy)]
pub(super) struct KeyBounds<'bound> {
    ordered: &'static str,
    hashed: &'static str,
    /// In the keys of either kind, where the impl writes them.
    written: &'bound str,
}

impl<'bound> KeyBounds<'bound> {
    /// What keys are written by.
    pub(super) const fn written(bound: &'bound str) -> Self {
        KeyBounds {
            ordered: "",
            hashed: "",
            written: bound,
        }
    }
}

/// Where an impl does not rebuild a collection, its keys need nothing more.
pub(super) const UNKEYED: KeyBounds<'static> = KeyBounds::written("");

/// Where an impl reads one, an ordered collection is rebuilt by comparing its keys, and a
/// hashed one by hashing them and comparing them for equality.
pub(super) const READ_KEYS: KeyBounds<'static> = KeyBounds {
    ordered: " + crate::__rydshift_extern_core::cmp::Ord",
    hashed: " + crate::__rydshift_extern_core::cmp::Eq + crate::__rydshift_extern_core::hash::Hash",
    written: "",
};

/// The parameters of an impl of `bound` for a record's type, each type a field reads bounded by
/// it, and by `keys` too where it is in the keys of a collection, and each lifetime as declared,
/// the type at them, and what the type's declaration requires of them, with `bound` for each type
/// its fields cross through: nothing for a type generic over nothing. A type only a marker or
/// such a type names is bounded by nothing of the codec's.
pub(super) fn generics(
    record: &Record,
    bound: &str,
    keys: KeyBounds<'_>,
) -> (String, String, String) {
    if record.parameters.is_empty() {
        return (String::new(), record.name.clone(), String::new());
    }
    let mut declared = Vec::new();
    let mut named = Vec::new();
    for parameter in &record.parameters {
        match parameter {
            RecordParameter::Type {
                name,
                sized,
                keyed,
                read,
            } => {
                let (codec, written) = match *read && !bound.is_empty() {
                    true if *keyed != Keyed::default() => (format!(" + {bound}"), keys.written),
                    true => (format!(" + {bound}"), ""),
                    false => (String::new(), ""),
                };
                let ordered = if keyed.ordered { keys.ordered } else { "" };
                let hashed = if keyed.hashed { keys.hashed } else { "" };
                let bounds = format!("{codec}{written}{ordered}{hashed}{}", relaxed(*sized));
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
    // A type that may be a key is written by reference too, as both halves of its codec are.
    let through = record
        .through
        .iter()
        .map(|ty| format!("{ty}: {bound}{}", keys.written));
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

/// What a type parameter declared `sized` or not adds to its bounds.
pub(super) fn relaxed(sized: bool) -> &'static str {
    if sized {
        ""
    } else {
        " + ?crate::__rydshift_extern_core::marker::Sized"
    }
}
