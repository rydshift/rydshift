//! The island's half of the lending of a struct or an enum that borrows, and of a value it keeps
//! inside one: what an export holds for it, read field by field, and the value lent from that.

use super::super::classification::records::{Fields, Record, RecordParameter, RecordShape};
use super::WIRE_MODULE;
use super::records::{UNKEYED, Writing, field_count, generics, relaxed, written};

/// The types and constants a lent record's codec is generic over, as an impl declares them after
/// its lifetime, and the record's type with each of its own lifetimes at `lifetime`. A lent
/// record's types are named by no field but a marker's, and live as long as what holds them,
/// which is named at `'static`.
fn lent_parameters(record: &Record, lifetimes: usize, lifetime: &str) -> (String, String) {
    if record.parameters.is_empty() {
        let named = if lifetimes == 0 {
            record.name.clone()
        } else {
            format!("{}<{}>", record.name, vec![lifetime; lifetimes].join(", "))
        };
        return (String::new(), named);
    }
    let mut declared = Vec::new();
    let mut named = Vec::new();
    for parameter in &record.parameters {
        match parameter {
            RecordParameter::Type { name, sized, .. } => {
                declared.push(format!("{name}: 'static{}", relaxed(*sized)));
                named.push(name.clone());
            }
            RecordParameter::Const { name, ty } => {
                declared.push(format!("const {name}: {ty}"));
                named.push(name.clone());
            }
            RecordParameter::Lifetime { .. } => named.push(lifetime.to_owned()),
        }
    }
    (
        declared
            .iter()
            .map(|parameter| format!(", {parameter}"))
            .collect(),
        format!("{}<{}>", record.name, named.join(", ")),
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
    let ok = "crate::__rydshift_extern_core::result::Result::Ok";
    let refused = format!(
        "index => crate::__rydshift_extern_core::result::Result::Err({wire}::Malformed::Variant(index))"
    );
    let (declared, held) = lent_parameters(record, lifetimes, "'held");
    let (_, fixed) = lent_parameters(record, lifetimes, "'static");
    let (_, elided) = lent_parameters(record, lifetimes, "'_");
    let generic = declared
        .strip_prefix(", ")
        .map(|declared| format!("<{declared}>"))
        .unwrap_or_default();
    let required = if record.bounds.is_empty() {
        String::new()
    } else {
        format!(" where {}", record.bounds.join(", "))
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
    // What is lent is let go of after the call field by field, with no `Drop` of the record's
    // run: the program drops its own.
    format!(
        "impl<'held{declared}> {lend}::Lent<'held> for {held}{required} {{ type Held = {lend}::LentFields<{fixed}>; fn lend(held: &'held Self::Held) -> crate::__rydshift_extern_core::result::Result<Self, {wire}::Malformed> {{ {lent} }} }} impl{generic} {lend}::LentRecord for {fixed}{required} {{ fn held(input: &mut {wire}::Input<'_>) -> crate::__rydshift_extern_core::result::Result<{lend}::LentFields<Self>, {wire}::Malformed> {{ {read} }} }} impl{generic} {wire}::Forget for {elided}{required} {{ fn forget(self) {{ {} }} }}",
        written(shape, Writing::Forget),
    )
}

/// The island's half of the codec of a value it keeps, inside a value of another type: its
/// handle. Read of what is lent behind a shared reference, or of a `copied` type, it is a copy of
/// the value where it is kept, let go of without its destructor where it is lent; read of what the
/// host gives up, it is moved out of there. One generic over types no field reads crosses at any
/// of them.
pub(super) fn kept_codec(record: &Record, lifetimes: usize, copied: bool) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let (declared, kept, required) = if record.parameters.is_empty() {
        // A lifetime is elided, not left out: a crate may deny paths that hide one.
        let kept = if lifetimes == 0 {
            record.name.clone()
        } else {
            format!("{}<{}>", record.name, vec!["'_"; lifetimes].join(", "))
        };
        (String::new(), kept, String::new())
    } else {
        generics(record, "", UNKEYED)
    };
    let copy = format!("unsafe {{ {wire}::handle::copied(address) }}");
    let read = if copied {
        copy
    } else {
        format!(
            "if input.gives_up() {{ unsafe {{ {wire}::handle::take(address) }} }} else {{ {copy} }}"
        )
    };
    let written = format!(
        "output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), {wire}::TooLong>"
    );
    format!(
        "impl{declared} {wire}::Encode for {kept}{required} {{ fn encode(&self, {written} {{ {wire}::Encode::encode(&{wire}::handle::show(self), output) }} }} impl{declared} {wire}::Give for {kept}{required} {{ fn give(self, {written} {{ {wire}::Encode::encode(&{wire}::handle::give(self), output) }} }} impl{declared} {wire}::Decode for {kept}{required} {{ fn decode(input: &mut {wire}::Input<'_>) -> crate::__rydshift_extern_core::result::Result<Self, {wire}::Malformed> {{ let address = <{wire}::handle::Address as {wire}::Decode>::decode(input)?; crate::__rydshift_extern_core::result::Result::Ok({read}) }} }} impl{declared} {wire}::Forget for {kept}{required} {{ fn forget(self) {{ crate::__rydshift_extern_core::mem::forget(self) }} }} "
    )
}
