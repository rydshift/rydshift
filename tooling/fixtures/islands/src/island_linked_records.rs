//! A linked crate's structs and enums of plain data, which no island function of their own
//! crate names, cross field by field at their arguments: given, given back, lent and changed
//! through a mutable borrow. The crate that hands one to its island writes its codec, generic
//! over what the type is and requiring what its declaration requires.

use fixtures_islands_dependency::{Reading, Wrapped};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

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
}
