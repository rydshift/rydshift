//! Covers: fixtures_islands::island_linked_records, fixtures_islands::island_unsized_handles.
//! A linked crate's structs and enums of plain data, which no island function of their own
//! crate names, cross field by field at their arguments: given, given back, lent and changed
//! through a mutable borrow. The crate that hands one to its island writes its codec, generic
//! over what the type is and requiring what its declaration requires. A linked crate's types
//! whose size only a pointer knows stay in the island, held by their addresses and their
//! pointers' metadata: shown, lent, measured through a reference to them, and given in their
//! boxes, changed and dropped.

use fixtures_islands_dependency::{Reading, Wrapped};
use fixtures_islands_handle_dependency::{Described, Measured, Spelled};

use crate::aside::set_aside;

fn doubled(value: Wrapped<f64>) -> Wrapped<f64> {
    set_aside!();
    Wrapped(value.0 * 2.0)
}

fn widened(reading: Reading<u32>) -> Reading<u64> {
    set_aside!();
    match reading {
        Reading::Missing => Reading::Missing,
        Reading::Exact(value) => Reading::Exact(u64::from(value) * 3),
        Reading::Between { low, high } => Reading::Between {
            low: u64::from(low),
            high: u64::from(high) + 1,
        },
    }
}

fn exact(readings: &[Reading<Wrapped<i8>>]) -> Vec<Wrapped<i8>> {
    set_aside!();
    readings
        .iter()
        .filter_map(|reading| match reading {
            Reading::Exact(value) => Some(*value),
            Reading::Missing | Reading::Between { .. } => None,
        })
        .collect()
}

fn bumped(value: &mut Wrapped<Option<String>>) {
    set_aside!();
    if let Some(text) = &mut value.0 {
        text.push('+');
    } else {
        value.0 = Some("new".to_owned());
    }
}

pub fn main() {
    println!("{:?}", doubled(Wrapped(1.25)));
    println!("{:?}", doubled(Wrapped(f64::NAN)).0.is_nan());
    println!("{:?}", widened(Reading::Missing));
    println!("{:?}", widened(Reading::Exact(u32::MAX)));
    println!("{:?}", widened(Reading::Between { low: 4, high: 9 }));
    let readings = [
        Reading::Exact(Wrapped(-3)),
        Reading::Missing,
        Reading::Between {
            low: Wrapped(i8::MIN),
            high: Wrapped(i8::MAX),
        },
        Reading::Exact(Wrapped(i8::MAX)),
    ];
    println!("{:?}", exact(&readings));
    let mut held = Wrapped(None);
    bumped(&mut held);
    bumped(&mut held);
    println!("{held:?}");
    let bytes = *b"spelled";
    let spelled = Spelled::new(&bytes);
    let tail = spelled.tail(3);
    println!("{} {} {}", spelled.text(), tail.text(), (&tail).measure());
    let mut boxed = Spelled::boxed("loud");
    boxed.shout();
    println!("{} {}", boxed.text(), (&&*boxed).measure());
    drop(boxed);
    let described = Described::boxed(7);
    println!("{}", described.text());
}
