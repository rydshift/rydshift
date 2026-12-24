//! What an export writes of what an island function gave back, as its crossing says.

use super::super::classification::crossing::{Given, GivenPart, LentValues};
use super::super::classification::handles::InstanceRecord;
use super::super::classification::shape::Shape;
use super::WIRE_MODULE;

/// The places an export holds for what each parameter was lent to change, which a mutable
/// reference the function gives back is found in.
pub(super) const LENT_PLACES: &str = "lent_places";

/// The statements that write `value`, which is what a function gave back or a part of it,
/// to `output` as `given` says. `depth` keeps the names of the parts of one apart.
pub(super) fn give(given: &Given, value: &str, output: &str, depth: usize) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let encode = |what: &str| format!("{wire}::Encode::encode(&{what}, {output})?; ");
    // What the function gave back is moved into what is written: an error's payload stays in
    // the island.
    let given_value = |what: &str| format!("{wire}::Give::give({what}, {output})?; ");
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
    let writer = |inner: &Given| {
        format!(
            "|given{depth}, written{depth}| {{ {}crate::__rydshift_extern_core::result::Result::Ok(()) }}",
            give(
                inner,
                &format!("given{depth}"),
                &format!("written{depth}"),
                depth.saturating_add(1)
            )
        )
    };
    // A container of any number of values, each written as it is moved out.
    let through = |function: &str, inners: &[&Given]| {
        let writers = inners
            .iter()
            .map(|inner| writer(inner))
            .collect::<Vec<_>>()
            .join(", ");
        format!("{wire}::{function}({value}, {output}, {writers})?; ")
    };
    match given {
        Shape::Part(GivenPart::Encoded | GivenPart::Held) => given_value(value),
        Shape::Part(GivenPart::ShownError) => encode(&format!("{wire}::error::show({value})")),
        Shape::Part(GivenPart::Handle(InstanceRecord::Unrecorded)) => {
            encode(&format!("{wire}::handle::give({value})"))
        }
        Shape::Part(GivenPart::Handle(InstanceRecord::Wire(host))) => encode(&format!(
            "{}::handle::give_instanced({value})",
            recording_wire(host.as_deref())
        )),
        Shape::Part(GivenPart::Shown) => encode(&format!("{wire}::handle::show({value})")),
        Shape::Part(GivenPart::ShownElements) => {
            encode(&format!("{wire}::handle::show_elements({value})"))
        }
        Shape::Option(inner) => format!(
            "match {value} {{ {}{}}} ",
            side(
                "crate::__rydshift_extern_core::option::Option::None",
                0,
                None
            ),
            side(
                "crate::__rydshift_extern_core::option::Option::Some",
                1,
                Some(inner)
            )
        ),
        Shape::Result(success, failure) => format!(
            "match {value} {{ {}{}}} ",
            side(
                "crate::__rydshift_extern_core::result::Result::Ok",
                0,
                Some(success)
            ),
            side(
                "crate::__rydshift_extern_core::result::Result::Err",
                1,
                Some(failure)
            )
        ),
        Shape::ControlFlow(broken, continued) => format!(
            "match {value} {{ {}{}}} ",
            side(
                "crate::__rydshift_extern_core::ops::ControlFlow::Continue",
                0,
                Some(continued)
            ),
            side(
                "crate::__rydshift_extern_core::ops::ControlFlow::Break",
                1,
                Some(broken)
            )
        ),
        Shape::Tuple(fields) => {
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
        Shape::Vec(inner) => through("parts::give_vec", &[inner]),
        Shape::Slice(inner) => through("parts::give_slice", &[inner]),
        Shape::VecDeque(inner) => through("sequences::give_deque", &[inner]),
        Shape::LinkedList(inner) => through("sequences::give_list", &[inner]),
        Shape::BinaryHeap(inner) => through("sequences::give_heap", &[inner]),
        Shape::BTreeMap(key, value) => through("ordered::give_map", &[key, value]),
        Shape::BTreeSet(inner) => through("ordered::give_set", &[inner]),
        Shape::HashMap(hashed) => through(
            "hashed::give_hash_map",
            &[&hashed.state, &hashed.key, &hashed.value],
        ),
        Shape::HashSet(inner, state) => through("hashed::give_hash_set", &[state, inner]),
        // A range is its start, then its end.
        Shape::Range(inner) => {
            let (start, end) = (format!("given{depth}_0"), format!("given{depth}_1"));
            format!(
                "{{ let crate::__rydshift_extern_core::ops::Range {{ start: {start}, end: {end} }} = {value}; {}{}}} ",
                give(inner, &start, output, depth.saturating_add(1)),
                give(inner, &end, output, depth.saturating_add(1))
            )
        }
        // A boxed value the island keeps stays in its box, which may hold what only a pointer
        // knows the size of.
        Shape::Box(inner) if let Shape::Part(GivenPart::Handle(record)) = &**inner => {
            encode(&match record {
                InstanceRecord::Unrecorded => format!("{wire}::handle::give_boxed({value})"),
                InstanceRecord::Wire(host) => format!(
                    "{}::handle::give_boxed_instanced({value})",
                    recording_wire(host.as_deref())
                ),
            })
        }
        Shape::Box(inner) => format!(
            "{{ let given{depth} = *{value}; {}}} ",
            give(
                inner,
                &format!("given{depth}"),
                output,
                depth.saturating_add(1)
            )
        ),
        Shape::Array(inner) => format!(
            "for given{depth} in {value} {{ {}}} ",
            give(
                inner,
                &format!("given{depth}"),
                output,
                depth.saturating_add(1)
            )
        ),
        // The program takes back the value the proxy holds by its entry.
        Shape::Part(GivenPart::Place) => encode(&format!(
            "{wire}::located::located(&mut *{value}, {LENT_PLACES})"
        )),
        Shape::Part(GivenPart::Proxy { .. }) => encode(&format!("{value}.0.given_entry()")),
    }
}

/// The wire a value records its instance in: that of the crate `host` that declares its type, or
/// this crate's.
fn recording_wire(host: Option<&str>) -> String {
    host.map_or_else(
        || format!("crate::{WIRE_MODULE}"),
        super::bridged::host_wire,
    )
}

/// The statement that starts noting where an export reads each value it is lent behind a shared
/// reference, where its answer says where references it gives back to one refer
/// (`lent_values.rs`).
pub(super) fn lent_frame(lent_values: LentValues) -> String {
    match lent_values {
        LentValues::Copied => String::new(),
        LentValues::Placed => {
            format!("let _lent_values = crate::{WIRE_MODULE}::lent_values::Frame::enter(input); ")
        }
    }
}

/// The statements `written` makes that write an answer to `buffer`, which note each reference
/// in it to a value the export was lent, where it says where those refer.
pub(super) fn answering(
    lent_values: LentValues,
    buffer: &str,
    written: impl Fn(&str) -> String,
) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    match lent_values {
        LentValues::Copied => written(buffer),
        LentValues::Placed => format!(
            "{wire}::lent_values::answering({buffer}, |answered| -> crate::__rydshift_extern_core::result::Result<(), {wire}::TooLong> {{ {}crate::__rydshift_extern_core::result::Result::Ok(()) }})?; ",
            written("answered")
        ),
    }
}

/// The statements that write, after an answer that starts `at` bytes into `output`, where the
/// references it gave to what the export was lent refer.
pub(super) fn given_lent(lent_values: LentValues, output: &str, at: &str) -> String {
    match lent_values {
        LentValues::Copied => String::new(),
        LentValues::Placed => {
            format!("crate::{WIRE_MODULE}::lent_values::write_given({output}, {at})?; ")
        }
    }
}

/// How an export that wrote its answer apart from what it changed puts the answer after it.
pub(super) fn extended(lent_values: LentValues) -> String {
    match lent_values {
        LentValues::Copied => "output.extend(written?)".to_owned(),
        LentValues::Placed => format!(
            "{{ let answered_at = output.len(); output.extend(written?); {}}}",
            given_lent(lent_values, "output", "answered_at")
        ),
    }
}
