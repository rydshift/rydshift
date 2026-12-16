//! What an export reads of a value an island function takes, or is lent to change, that holds
//! values the island keeps.

use super::super::classification::crossing::{Taken, TakenPart};
use super::super::classification::shape::Shape;
use super::WIRE_MODULE;

/// The expression that reads a value from `input`, a mutable reference to what is read, as
/// `taken` says. `depth` keeps the names of the readers inside one apart.
pub(super) fn take(taken: &Taken, input: &str, depth: usize) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let read = format!("{wire}::Decode::decode({input})?");
    // As deep as the type nests, far short of the most a `usize` counts.
    let inner_depth = depth.saturating_add(1);
    let reader = |inner: &Taken| {
        let inner_input = format!("input{depth}");
        format!(
            "|{inner_input}| crate::__rydshift_extern_core::result::Result::Ok({})",
            take(inner, &inner_input, inner_depth)
        )
    };
    let through =
        |function: &str, inner: &Taken| format!("{wire}::{function}({input}, {})?", reader(inner));
    let of_two = |function: &str, first: &Taken, second: &Taken| {
        format!(
            "{wire}::{function}({input}, {}, {})?",
            reader(first),
            reader(second)
        )
    };
    match taken {
        Shape::Part(TakenPart::Encoded) => read,
        Shape::Part(TakenPart::Held) => {
            format!("{wire}::Input::giving_up({input}, {wire}::Decode::decode)?")
        }
        Shape::Part(TakenPart::Moved(_)) => format!("unsafe {{ {wire}::handle::take({read}) }}"),
        Shape::Part(TakenPart::Copied(_)) => {
            format!("*unsafe {{ {wire}::handle::borrow_placed({read}) }}")
        }
        Shape::Option(inner) => through("parts::take_option", inner),
        Shape::Result(success, failure) => of_two("parts::take_result", success, failure),
        Shape::ControlFlow(broken, continued) => {
            of_two("parts::take_control_flow", broken, continued)
        }
        Shape::Tuple(fields) => {
            let fields = fields
                .iter()
                .map(|field| format!("{},", take(field, input, depth)))
                .collect::<String>();
            format!("({fields})")
        }
        Shape::Vec(inner) => through("parts::take_vec", inner),
        // A boxed value the island keeps is in its box, which may hold what only a pointer knows
        // the size of.
        Shape::Box(inner) if matches!(**inner, Shape::Part(TakenPart::Moved(_))) => {
            format!("unsafe {{ {wire}::handle::take_boxed({read}) }}")
        }
        Shape::Box(inner) => format!(
            "crate::__rydshift_extern_std::boxed::Box::new({})",
            take(inner, input, depth)
        ),
        Shape::Slice(inner) => through("parts::take_slice", inner),
        Shape::Array(inner) => through("parts::take_array", inner),
        Shape::VecDeque(inner) => through("sequences::take_deque", inner),
        Shape::LinkedList(inner) => through("sequences::take_list", inner),
        Shape::BinaryHeap(inner) => through("sequences::take_heap", inner),
        Shape::BTreeMap(key, value) => of_two("ordered::take_map", key, value),
        Shape::BTreeSet(inner) => through("ordered::take_set", inner),
        Shape::HashMap(hashed) => format!(
            "{wire}::hashed::take_hash_map({input}, {}, {}, {})?",
            reader(&hashed.state),
            reader(&hashed.key),
            reader(&hashed.value)
        ),
        Shape::HashSet(inner, state) => of_two("hashed::take_hash_set", state, inner),
        Shape::Range(inner) => through("parts::take_range", inner),
    }
}
