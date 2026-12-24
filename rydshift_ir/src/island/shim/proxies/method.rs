//! A proxy's method: how it hands its arguments to the program's implementation through the host,
//! and how it reads what that implementation answers.

use super::super::super::classification::crossing::{Access, Borrowed};
use super::super::super::classification::homes::Safety;
use super::super::super::classification::proxies::{
    Answered, Arguments, Handed, IslandValueParameter, Kept, Place, Proxies, ProxyInput,
    ProxyMethod, Receiver, ReferenceIn,
};
use super::super::{SUPPORT_MODULE, WIRE_MODULE, values};
use super::generics::{Within, copied, made};
use super::kept::read;
use super::mentions::mention_of;
use super::{TYPES, made_at, mentioned_types, receiver_sugar};

/// A method that writes its arguments, calls the program's implementation, and reads its
/// answer. The program's panic unwinds through the island as its own; bytes the host broke end
/// the program, as nothing of it could go on from them.
pub(super) fn proxy_method(
    proxies: &Proxies,
    slot: usize,
    method: &ProxyMethod,
    within: Within,
) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let support = format!("crate::{SUPPORT_MODULE}");
    let unsafety = match method.safety {
        Safety::Safe => "",
        Safety::Unsafe => "unsafe ",
    };
    let mut generics: Vec<String> = method.lifetimes.clone();
    if !method.generics.is_empty() {
        generics.push(method.generics.clone());
    }
    let lifetimes = if generics.is_empty() {
        String::new()
    } else {
        format!("<{}>", generics.join(", "))
    };
    let where_clause = if method.where_clause.is_empty() {
        String::new()
    } else {
        format!(" where {}", method.where_clause)
    };
    let table = |parameter: usize| {
        method
            .island_values
            .get(parameter)
            .map_or_else(String::new, |value| {
                format!(
                    "{}::of::<{}>({})",
                    values::table_path(&value.values, &value.island_value),
                    made_at(value),
                    mentioned_types(value)
                )
            })
    };
    let names: Vec<String> = (0..method.inputs.len())
        .map(|index| {
            if index == 0 && method.receiver == Receiver::Taken {
                "self".to_owned()
            } else {
                format!("argument{index}")
            }
        })
        .collect();
    let declare = |(input, name): (&ProxyInput, &String)| format!("{name}: {}", input.ty);
    // A function trait's method takes its arguments as one tuple, which is opened before
    // anything else, so each field is written as an argument of its own.
    let (abi, declared, opened) = match method.arguments {
        Arguments::Separate => (
            "",
            method
                .inputs
                .iter()
                .zip(&names)
                .map(declare)
                .collect::<Vec<_>>()
                .join(", "),
            String::new(),
        ),
        Arguments::Tupled => {
            let taken = usize::from(method.receiver == Receiver::Taken);
            // The rust-call ABI knows a receiver only as `self`, `&self` or `&mut self` are
            // written, and a typed one as the tuple it takes.
            let mut declared: Vec<String> = method
                .inputs
                .iter()
                .take(taken)
                .map(|input| receiver_sugar(&input.ty))
                .collect();
            let fields: Vec<String> = method
                .inputs
                .iter()
                .skip(taken)
                .map(|input| format!("{}, ", input.ty))
                .collect();
            declared.push(format!("arguments: ({})", fields.concat()));
            let opened: Vec<String> = names
                .iter()
                .skip(taken)
                .map(|name| format!("{name}, "))
                .collect();
            (
                "extern \"rust-call\" ",
                declared.join(", "),
                format!("let ({}) = arguments; ", opened.concat()),
            )
        }
    };
    let broke = format!("{support}::host_broke(&failure)");
    let mut written = String::new();
    let mut receiver = None;
    // What gives each copy the program changes an entry of its own.
    let mut renewed = String::new();
    // The text each formatter the island lent was written, read after the answer.
    let mut formatted = String::new();
    // What reads back each value the program was lent to change.
    let mut lent_out: Vec<(usize, String)> = Vec::new();
    // Moves the value last lent out of its place, by its function of `wire::lent_out`.
    let lend_out = |lent_out: &[(usize, String)]| {
        lent_out.last().map_or_else(String::new, |(index, lent)| {
            format!(
                "let mut lent{index} = match {wire}::lent_out::{lent} {{ crate::__rydshift_extern_core::result::Result::Ok(lent) => lent, crate::__rydshift_extern_core::result::Result::Err(failure) => {broke} }}; "
            )
        })
    };
    let bound = |index: usize, value: &IslandValueParameter| {
        format!(
            "let types{index} = {}::bind::<{}>({}); ",
            values::table_path(&value.values, &value.island_value),
            made_at(value),
            mentioned_types(value)
        )
    };
    for (index, (input, name)) in method.inputs.iter().zip(&names).enumerate() {
        // A mention's value is held as the mention, which reaches what it holds through `Proxy`.
        let held = |slot: usize, place: &str, entry: &str| match (within, mention_of(proxies, slot))
        {
            (Within::Mentions, Some(_)) => {
                format!("{wire}::proxy::Proxy::{entry}({place})")
            }
            (Within::Mentions | Within::Call, _) => format!("{name}.0.{entry}()"),
        };
        let entry = match input.crossing {
            Handed::Proxy {
                slot: handed,
                access: Access::Moved | Access::Copied,
            } => held(handed, &format!("&{name}"), "given_entry"),
            Handed::Proxy {
                slot: handed,
                access,
            } => {
                // What the program changes of a copy is that copy's alone.
                if access == Access::Mutable && copied(proxies, handed) {
                    renewed.push_str(&format!("{wire}::proxy::Proxy::renew(&mut *{name}); "));
                }
                held(handed, &format!("&*{name}"), "entry")
            }
            Handed::SharedObject => {
                written.push_str(&format!(
                    "if let crate::__rydshift_extern_core::result::Result::Err(failure) = {wire}::Give::give({wire}::objects::Shared::shared({name}), &mut input) {{ {broke} }} "
                ));
                continue;
            }
            // What is moved is given up, as the value the program reads is its own.
            Handed::Encoded {
                access: Access::Moved,
            } => {
                written.push_str(&format!(
                    "if let crate::__rydshift_extern_core::result::Result::Err(failure) = {wire}::Give::give({name}, &mut input) {{ {broke} }} "
                ));
                continue;
            }
            Handed::Placed => {
                written.push_str(&format!(
                    "if let crate::__rydshift_extern_core::result::Result::Err(failure) = {wire}::lent_where::lent({name}, &mut input) {{ {broke} }} "
                ));
                continue;
            }
            Handed::Encoded { .. } | Handed::Lent => {
                written.push_str(&format!(
                    "if let crate::__rydshift_extern_core::result::Result::Err(failure) = {wire}::Encode::encode(&{name}, &mut input) {{ {broke} }} "
                ));
                continue;
            }
            // Text and runs of the island's own in it say where they lie.
            Handed::Addressed { access } => {
                let write = match access {
                    Access::Moved => format!("{wire}::Give::give({name}, &mut input)"),
                    Access::Copied | Access::Shared | Access::Mutable => {
                        format!("{wire}::Encode::encode(&{name}, &mut input)")
                    }
                };
                written.push_str(&format!(
                    "if let crate::__rydshift_extern_core::result::Result::Err(failure) = {wire}::lent_where::addressed(|| {write}) {{ {broke} }} "
                ));
                continue;
            }
            // A value the island keeps is written as its handle: given up where it is moved, and
            // shown for the call where it is borrowed.
            // What the program may change is moved to it, and what it left is read back.
            Handed::Kept { replaced: true, .. } => {
                lent_out.push((index, format!("lend_kept({name}, &mut input)")));
                written.push_str(&lend_out(&lent_out));
                continue;
            }
            Handed::IslandValue {
                parameter,
                replaced: true,
                ..
            } => {
                if let Some(value) = method.island_values.get(parameter) {
                    written.push_str(&bound(index, value));
                }
                lent_out.push((
                    index,
                    format!(
                        "lend_island_value({name}, {}, &mut input)",
                        table(parameter)
                    ),
                ));
                written.push_str(&lend_out(&lent_out));
                continue;
            }
            Handed::Changed(place) => {
                let read = |kept: Option<Kept>| {
                    let value = kept.map_or_else(
                        || format!("{wire}::Decode::decode(left)"),
                        |kept| {
                            format!(
                                "crate::__rydshift_extern_core::result::Result::Ok({})",
                                read(&kept, "left", 0)
                            )
                        },
                    );
                    format!("|left: &mut {wire}::Input<'_>| {value}")
                };
                let lent = match place {
                    Place::Whole => {
                        format!("lend({name}, &mut input, {})", read(input.kept.clone()))
                    }
                    Place::Elements => format!(
                        "lend_slice({name}, &mut input, {})",
                        read(input.kept.clone().map(|kept| Kept::Slice(Box::new(kept))))
                    ),
                    Place::Text => format!("lend_str({name}, &mut input)"),
                    Place::IoSlices => format!("lend_io_slices({name}, &mut input)"),
                };
                lent_out.push((index, lent));
                written.push_str(&lend_out(&lent_out));
                continue;
            }
            Handed::Kept { access, .. } => {
                let placed = match access {
                    Access::Moved | Access::Copied => format!("{wire}::handle::give({name})"),
                    Access::Shared | Access::Mutable => format!("{wire}::handle::show(&*{name})"),
                };
                written.push_str(&format!(
                    "if let crate::__rydshift_extern_core::result::Result::Err(failure) = {wire}::Encode::encode(&{placed}, &mut input) {{ {broke} }} "
                ));
                continue;
            }
            Handed::Given => {
                written.push_str(&format!(
                    "if let crate::__rydshift_extern_core::result::Result::Err(failure) = {wire}::Give::give({name}, &mut input) {{ {broke} }} "
                ));
                continue;
            }
            Handed::Formatter => {
                written.push_str(&format!(
                    "if let crate::__rydshift_extern_core::result::Result::Err(failure) = {wire}::Encode::encode(&{wire}::format::Spec::of({name}), &mut input) {{ {broke} }} "
                ));
                formatted.push_str(&format!(
                    "let value = match <crate::__rydshift_extern_std::boxed::Box<str> as {wire}::Decode>::decode(&mut answer) {{ crate::__rydshift_extern_core::result::Result::Ok(text) => match {name}.write_str(&text) {{ crate::__rydshift_extern_core::result::Result::Ok(()) => value, crate::__rydshift_extern_core::result::Result::Err(error) => crate::__rydshift_extern_core::result::Result::Err(error) }}, crate::__rydshift_extern_core::result::Result::Err(failure) => {broke} }}; "
                ));
                continue;
            }
            // A value of the method's own parameter is the island's, which the program holds by
            // an entry: one lent leaves the table as the call returns.
            Handed::IslandValue {
                parameter, access, ..
            } => {
                // The types of its family are bound for the call, which a method of no value
                // the program calls is called for.
                if let Some(value) = method.island_values.get(parameter) {
                    written.push_str(&bound(index, value));
                }
                let entry = match access {
                    Access::Moved | Access::Copied => {
                        format!("{wire}::island_values::give({name}, {})", table(parameter))
                    }
                    Access::Shared => {
                        written.push_str(&format!(
                            "let lent{index} = {wire}::island_values::lend({name}, {}); ",
                            table(parameter)
                        ));
                        format!("lent{index}.entry()")
                    }
                    Access::Mutable => {
                        written.push_str(&format!(
                            "let lent{index} = {wire}::island_values::lend_mut({name}, {}); ",
                            table(parameter)
                        ));
                        format!("lent{index}.entry()")
                    }
                };
                written.push_str(&format!(
                    "if let crate::__rydshift_extern_core::result::Result::Err(failure) = {wire}::Encode::encode(&{entry}, &mut input) {{ {broke} }} "
                ));
                continue;
            }
        };
        if index == 0 && method.receiver == Receiver::Taken {
            receiver = Some(entry);
        } else {
            written.push_str(&format!(
                "if let crate::__rydshift_extern_core::result::Result::Err(failure) = {wire}::Encode::encode(&{entry}, &mut input) {{ {broke} }} "
            ));
        }
    }
    // An island value the program gives back and no argument is of has its family's types bound
    // too: the program builds it by a function of no value, as `FromIterator::from_iter`.
    if let Answered::IslandValue { parameter } = &method.output.crossing
        && !method.inputs.iter().any(|input| matches!(&input.crossing, Handed::IslandValue { parameter: given, .. } if given == parameter))
        && let Some(value) = method.island_values.get(*parameter)
    {
        written.push_str(&format!(
            "let types_answered = {}::bind::<{}>({}); ",
            values::table_path(&value.values, &value.island_value),
            made_at(value),
            mentioned_types(value)
        ));
    }
    // The slot's place is one of the array's, which has one for each slot.
    let entry = receiver.unwrap_or_else(|| format!("{TYPES}.get()[{slot}]"));
    let answer = match (&method.output.crossing, &method.output.kept) {
        (Answered::Decoded, None) => format!(
            "match {wire}::Decode::decode(&mut answer) {{ crate::__rydshift_extern_core::result::Result::Ok(value) => value, crate::__rydshift_extern_core::result::Result::Err(failure) => {broke} }}"
        ),
        // What the answer borrows is read into what the island keeps, and lent from there.
        (Answered::Decoded, Some(kept)) => format!(
            "match (|| -> crate::__rydshift_extern_core::result::Result<{output}, {wire}::Malformed> {{ crate::__rydshift_extern_core::result::Result::Ok({read}) }})() {{ crate::__rydshift_extern_core::result::Result::Ok(value) => value, crate::__rydshift_extern_core::result::Result::Err(failure) => {broke} }}",
            output = method.output.ty,
            read = read(kept, "&mut answer", 0),
        ),
        // The program gives back an island value, which the island takes out of its table.
        (Answered::IslandValue { parameter }, _) => {
            let (table, ty) = method.island_values.get(*parameter).map_or_else(
                || (String::new(), String::new()),
                |value| {
                    (
                        values::table_path(&value.values, &value.island_value),
                        value.parameter.clone(),
                    )
                },
            );
            format!(
                "match {wire}::Decode::decode(&mut answer).and_then(|entry| {wire}::island_values::take::<{table}, {ty}>(entry)) {{ crate::__rydshift_extern_core::result::Result::Ok(value) => value, crate::__rydshift_extern_core::result::Result::Err(failure) => {broke} }}"
            )
        }
        // The receiver, given back as the method was called by it, or a value the call lends,
        // whose proxy the island keeps for the call.
        (
            Answered::Referenced {
                slot,
                borrowed,
                within: reference_in,
            },
            _,
        ) => {
            let receiver = names.first().filter(|_| {
                method.receiver == Receiver::Taken
                    && method.inputs.first().is_some_and(|input| matches!(input.crossing, Handed::Proxy { slot: at, access } if at == *slot && (access == Access::Mutable || *borrowed == Borrowed::Shared)))
            });
            let (same, keep) = match (receiver, borrowed) {
                (Some(receiver), Borrowed::Shared) => (format!("&*{receiver}"), "keep_shared"),
                (Some(receiver), Borrowed::Mutable) => (format!("&mut *{receiver}"), "keep_mut"),
                (None, Borrowed::Shared) => (
                    format!("{{ let failure = {wire}::Malformed::Proxy; {broke} }}"),
                    "keep_shared",
                ),
                (None, Borrowed::Mutable) => (
                    format!("{{ let failure = {wire}::Malformed::Proxy; {broke} }}"),
                    "keep_mut",
                ),
            };
            let lent = made(
                proxies,
                *slot,
                &match borrowed {
                    Borrowed::Shared => format!("{wire}::proxy::Held::lent(entry)"),
                    Borrowed::Mutable => format!("{wire}::proxy::Held::owned(entry)"),
                },
                within,
            );
            // The island may put another value in the place, which the host is told of before
            // the program's code is called again.
            let (lent, lend) = match borrowed {
                Borrowed::Shared => (lent, ""),
                Borrowed::Mutable => (format!("{wire}::places::Watched::of({lent})"), ".lend()"),
            };
            let referenced = format!(
                "match {wire}::Decode::decode(&mut answer) {{ crate::__rydshift_extern_core::result::Result::Ok(true) => {same}, crate::__rydshift_extern_core::result::Result::Ok(false) => match {wire}::Decode::decode(&mut answer) {{ crate::__rydshift_extern_core::result::Result::Ok(entry) => unsafe {{ {wire}::kept::{keep}({lent}) }}{lend}, crate::__rydshift_extern_core::result::Result::Err(failure) => {broke} }}, crate::__rydshift_extern_core::result::Result::Err(failure) => {broke} }}"
            );
            // An option's reference follows whether there is one.
            match reference_in {
                ReferenceIn::Answer => referenced,
                ReferenceIn::Option => format!(
                    "match {wire}::Decode::decode(&mut answer) {{ crate::__rydshift_extern_core::result::Result::Ok(false) => crate::__rydshift_extern_core::option::Option::None, crate::__rydshift_extern_core::result::Result::Ok(true) => crate::__rydshift_extern_core::option::Option::Some({referenced}), crate::__rydshift_extern_core::result::Result::Err(failure) => {broke} }}"
                ),
            }
        }
        (Answered::Proxy { slot }, _) => made(
            proxies,
            *slot,
            &format!(
                "{wire}::proxy::Held::owned(match {wire}::Decode::decode(&mut answer) {{ crate::__rydshift_extern_core::result::Result::Ok(entry) => entry, crate::__rydshift_extern_core::result::Result::Err(failure) => {broke} }})"
            ),
            within,
        ),
    };
    let left: String = lent_out
        .iter()
        .map(|(index, _)| {
            format!(
                "if let crate::__rydshift_extern_core::result::Result::Err(failure) = lent{index}.settle(&mut left) {{ {broke} }} "
            )
        })
        .collect();
    let settled = if left.is_empty() {
        String::new()
    } else {
        format!(
            "let left = {wire}::proxy::left(); let mut left = {wire}::Input::new(&left); {left}if let crate::__rydshift_extern_core::result::Result::Err(failure) = left.finish() {{ {broke} }} "
        )
    };
    format!(
        "{unsafety}{abi}fn {name}{lifetimes}({declared}) -> {output}{where_clause} {{ {opened}{renewed}let entry: u64 = {entry}; let mut input = crate::__rydshift_extern_std::vec::Vec::new(); {written}let called = {wire}::proxy::Held::call(entry, {index}, &input); {settled}let written = match called {{ crate::__rydshift_extern_core::result::Result::Ok(written) => written, crate::__rydshift_extern_core::result::Result::Err({wire}::proxy::Called::Panicked {{ panic, message }}) => {support}::program_panicked(panic, message), crate::__rydshift_extern_core::result::Result::Err(failure) => {broke} }}; let mut answer = {wire}::Input::new(&written); let value = {answer}; {formatted}if let crate::__rydshift_extern_core::result::Result::Err(failure) = answer.finish() {{ {broke} }} value }} ",
        name = method.name,
        output = method.output.ty,
        index = method.index,
    )
}
