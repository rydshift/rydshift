//! The island's half of the lending of a struct or an enum, read field by field with what each
//! borrows, and of a value it keeps inside one.

use super::super::classification::handles::Instances;
use super::super::classification::records::{KeptValue, Record, RecordParameter, RecordShape};
use super::WIRE_MODULE;
use super::records::{forgetting_body, generics, read};

/// `text` with each lifetime `record` declares named `'held`.
fn at_the_hold(record: &Record, text: &str) -> String {
    let mut held = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('\'') {
        held.push_str(before);
        let named: String = after
            .chars()
            .take_while(|letter| letter.is_alphanumeric() || *letter == '_')
            .collect();
        let declared = record.parameters.iter().any(
            |parameter| matches!(parameter, RecordParameter::Lifetime { name } if name.strip_prefix('\'') == Some(named.as_str())),
        );
        held.push('\'');
        held.push_str(if declared { "held" } else { &named });
        rest = after.strip_prefix(named.as_str()).unwrap_or(after);
    }
    held.push_str(rest);
    held
}

/// The parameters of an impl for a record's type each of whose `lifetimes` lifetimes is the one
/// of the hold, the type there, and what its declaration requires: each type a field reads is
/// bounded by `bound`.
pub(super) fn held_generics(
    record: &Record,
    lifetimes: usize,
    bound: &str,
) -> (String, String, String) {
    if record.parameters.is_empty() {
        let named = if lifetimes == 0 {
            record.name.clone()
        } else {
            format!("{}<{}>", record.name, vec!["'held"; lifetimes].join(", "))
        };
        return ("<'held>".to_owned(), named, String::new());
    }
    let mut over = record.clone();
    over.parameters
        .retain(|parameter| !matches!(parameter, RecordParameter::Lifetime { .. }));
    let (declared, _, required) = generics(&over, bound);
    let named: Vec<&str> = record
        .parameters
        .iter()
        .map(|parameter| match parameter {
            RecordParameter::Type { name, .. } | RecordParameter::Const { name, .. } => {
                name.as_str()
            }
            RecordParameter::Lifetime { .. } => "'held",
        })
        .collect();
    let declared = match declared.strip_prefix('<') {
        Some(rest) if !rest.starts_with('>') => format!("<'held, {rest}"),
        Some(_) | None => "<'held>".to_owned(),
    };
    (
        at_the_hold(record, &declared),
        format!("{}<{}>", record.name, named.join(", ")),
        at_the_hold(record, &required),
    )
}

/// The island's half of the lending of a struct or an enum: read field by field in the order the
/// host writes them, each with what it borrows held by the export. No field's type is named. One
/// that borrows for the rest of the run is lent at `'static` alone.
pub(super) fn lent_codec(record: &Record, shape: &RecordShape, lifetimes: usize) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let (declared, named, required) =
        held_generics(record, lifetimes, &format!("{wire}::lend::Lent<'held>"));
    let field = |variant: usize, index: usize| {
        if record.run_lived.contains(&(variant, index)) {
            format!("{wire}::Decode::decode(input)?")
        } else {
            format!("{wire}::lend::Lent::lend(input, held)?")
        }
    };
    let written = format!(
        "{wire}::lend::Lent<'held> for {named}{required} {{ fn lend(input: &mut {wire}::Input<'_>, held: &'held {wire}::lend::Held) -> crate::__rydshift_extern_core::result::Result<Self, {wire}::Malformed> {{ {} }} }}",
        read(shape, &field)
    );
    if record.lasting {
        let declared = match declared.strip_prefix("<'held, ") {
            Some(rest) => format!("<{rest}"),
            None => String::new(),
        };
        format!("impl{declared} {written}").replace("'held", "'static")
    } else {
        format!("impl{declared} {written}")
    }
}

/// How the island lets go of what it was lent of a struct or an enum that borrows: field by
/// field, with no `Drop` of the record's run, which the program runs for its own.
pub(super) fn lent_forgetting(record: &Record, shape: &RecordShape, lifetimes: usize) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let (declared, named, required) = held_generics(record, lifetimes, &format!("{wire}::Forget"));
    format!(
        "impl{declared} {wire}::Forget for {named}{required} {{ {} }}",
        forgetting_body(shape)
    )
}

/// How the codec `to` lends a value of `record`, which holds no borrow it reads: as the value
/// `to` decodes. One the island `keeps`, held by the handles of the codec `from`, is lent behind
/// a reference where it is kept.
pub(super) fn read_lending(record: &Record, (to, from): (&str, &str), keeps: bool) -> String {
    let lifetimes = 0;
    let (declared, named, required) = held_generics(record, lifetimes, &format!("{to}::Decode"));
    let result = "crate::__rydshift_extern_core::result::Result";
    let places = if keeps {
        let placed = format!(
            "let address = <{to}::handle::Address as {to}::Decode>::decode(input)?; let placed = {from}::handle::Placed::at({from}::handle::Address(address.0));"
        );
        let malformed = format!("{to}::Malformed");
        let method = |name: &str, output: &str, bounds: &str, body: &str| {
            format!(
                " fn {name}(input: &mut {to}::Input<'_>, _held: &'held {to}::lend::Held) -> {result}<{output}, {malformed}> where Self: {bounds} + 'held {{ {body} }}"
            )
        };
        let lent = format!("{to}::Forget");
        let changed = format!("{to}::Give + {to}::Forget");
        let elements = format!(
            "let start = <usize as {to}::Decode>::decode(input)?; let length = <usize as {to}::Decode>::decode(input)?; let elements = {from}::handle::Elements {{ start: {from}::handle::Address(start), length }};"
        );
        let value = |borrow: &str| {
            format!("{placed} {result}::Ok(unsafe {{ {from}::handle::{borrow}(placed) }})")
        };
        let slice = |borrow: &str| {
            format!("{elements} {result}::Ok(unsafe {{ {from}::handle::{borrow}(elements) }})")
        };
        let changed_slice = format!(
            "{elements} {result}::Ok({to}::lend::Changing::lent(unsafe {{ {from}::handle::borrow_elements_mut(elements) }}))"
        );
        let changing = format!("{to}::lend::Changing<'held, [Self]>");
        [
            kept_referred((to, from)),
            method("lend_shared", "&'held Self", &lent, &value("borrow_placed")),
            method(
                "lend_changed",
                "&'held mut Self",
                &changed,
                &value("borrow_placed_mut"),
            ),
            method(
                "lend_elements",
                "&'held [Self]",
                &lent,
                &slice("borrow_elements"),
            ),
            method("lend_elements_changed", &changing, &changed, &changed_slice),
        ]
        .concat()
    } else {
        String::new()
    };
    format!(
        "impl{declared} {to}::lend::Lent<'held> for {named}{required} {{ fn lend(input: &mut {to}::Input<'_>, _held: &'held {to}::lend::Held) -> {result}<Self, {to}::Malformed> {{ <Self as {to}::Decode>::decode(input) }}{places} }}"
    )
}

/// Where the island keeps the value a reference to one of its own refers to, which the reference
/// borrows there: the address the host holds it by, read by the codec `to`, of the codec `from`.
pub(super) fn kept_referred((to, from): (&str, &str)) -> String {
    format!(
        " fn referred(input: &mut {to}::Input<'_>) -> crate::__rydshift_extern_core::result::Result<crate::__rydshift_extern_core::option::Option<*mut Self>, {to}::Malformed> {{ let address = <{to}::handle::Address as {to}::Decode>::decode(input)?; crate::__rydshift_extern_core::result::Result::Ok(crate::__rydshift_extern_core::option::Option::Some({from}::handle::referred::<Self>({from}::handle::Address(address.0)))) }}"
    )
}

/// The island's half of the codec of a value it keeps, inside a value of another type: its
/// handle. Read of what is lent behind a shared reference, or of a `Copy` type, it is a copy of
/// the value where it is kept, let go of without its destructor where it is lent; read of what the
/// host gives up, it is moved out of there. One generic over types no field reads crosses at any
/// of them.
pub(super) fn kept_codec(
    record: &Record,
    lifetimes: usize,
    value: KeptValue,
    instances: Instances,
) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let give = match instances {
        Instances::Alike => "give",
        Instances::Each => "give_instanced",
    };
    let (declared, kept, required) = if record.parameters.is_empty() {
        // A lifetime is elided, not left out: a crate may deny paths that hide one.
        let kept = if lifetimes == 0 {
            record.name.clone()
        } else {
            format!("{}<{}>", record.name, vec!["'_"; lifetimes].join(", "))
        };
        (String::new(), kept, String::new())
    } else {
        generics(record, "")
    };
    let read_as = |inside: &str| {
        format!(
            "unsafe {{ {wire}::handle::read(address, input, {wire}::handle::Inside::{inside}) }}"
        )
    };
    // One of a `Copy` type is given as a value of its own whoever holds the one it is of.
    let (encoded, read) = match value {
        KeptValue::Copy => (
            format!(
                "{wire}::handle::{give}(unsafe {{ crate::__rydshift_extern_core::ptr::read(self) }})"
            ),
            format!("unsafe {{ {wire}::handle::copied(address) }}"),
        ),
        KeptValue::Frozen => (format!("{wire}::handle::show(self)"), read_as("Frozen")),
        KeptValue::Changing => (format!("{wire}::handle::show(self)"), read_as("Changing")),
    };
    // A reference to one borrows it where it is kept, which a `Copy` one is read out of.
    let kept_where = match value {
        KeptValue::Copy => String::new(),
        KeptValue::Frozen | KeptValue::Changing => format!(
            " fn kept(input: &{wire}::Input<'_>) -> crate::__rydshift_extern_core::option::Option<*const Self> {{ {wire}::handle::shared(input) }}{}",
            kept_referred((&wire, &wire))
        ),
    };
    let walking = |member: &str| {
        format!(" fn walk(&self, walker: &mut {wire}::cells::Walker) {{ walker.{member}(self) }}")
    };
    let walked = match value {
        KeptValue::Copy => String::new(),
        KeptValue::Frozen => walking("named"),
        KeptValue::Changing => walking("kept"),
    };
    let written = format!(
        "output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), {wire}::TooLong>"
    );
    let lending = read_lending(
        &Record {
            parameters: record.parameters.clone(),
            name: kept.clone(),
            ..record.clone()
        },
        (&wire, &wire),
        true,
    );
    format!(
        "{lending} impl{declared} {wire}::Encode for {kept}{required} {{ fn encode(&self, {written} {{ {wire}::Encode::encode(&{encoded}, output) }} }} impl{declared} {wire}::Give for {kept}{required} {{ fn give(self, {written} {{ {wire}::Encode::encode(&{wire}::handle::{give}(self), output) }} }} impl{declared} {wire}::Decode for {kept}{required} {{ fn decode(input: &mut {wire}::Input<'_>) -> crate::__rydshift_extern_core::result::Result<Self, {wire}::Malformed> {{ let address = <{wire}::handle::Address as {wire}::Decode>::decode(input)?; crate::__rydshift_extern_core::result::Result::Ok({read}) }}{kept_where} }} impl{declared} {wire}::Forget for {kept}{required} {{ fn forget(self) {{ crate::__rydshift_extern_core::mem::forget(self) }}{walked} }} "
    )
}
