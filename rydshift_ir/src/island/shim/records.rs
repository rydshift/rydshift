//! The island's half of the codec of a struct or an enum of plain data: impls of the codec's
//! traits, written beside the exports of the module that declares the type, or of the crate's
//! root for a linked type, generic over what that type is.

use super::super::classification::{Fields, Record, RecordParameter, RecordShape};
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

/// The statements that write each of `fields`, bound by `pattern`, in order.
fn writes(fields: &Fields) -> String {
    (0..field_count(fields))
        .map(|index| format!("crate::{WIRE_MODULE}::Encode::encode(field{index}, output)?; "))
        .collect()
}

/// The island's half of the codec of a struct or an enum: its fields in the order they are
/// declared, after the number of the variant for an enum. No field's type is named; each is
/// whatever the type declares.
pub(super) fn record_codec(record: &Record) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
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
    let (encoding, encoded, required) = generics(record, &format!("{wire}::Encode"));
    let (decoding, decoded, _) = generics(record, &format!("{wire}::Decode"));
    format!(
        "impl{encoding} {wire}::Encode for {encoded}{required} {{ fn encode(&self, output: &mut ::std::vec::Vec<u8>) -> ::core::result::Result<(), {wire}::TooLong> {{ {encode} }} }} impl{decoding} {wire}::Decode for {decoded}{required} {{ fn decode(input: &mut {wire}::Input<'_>) -> ::core::result::Result<Self, {wire}::Malformed> {{ {decode} }} }}"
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
