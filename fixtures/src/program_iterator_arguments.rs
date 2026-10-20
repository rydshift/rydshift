//! Iterators of the program's handed to the standard library's adapters wherever one can go:
//! as the second iterator of a `chain` or a `zip`, through a type parameter, and as what a
//! `flat_map` closure gives or a `flatten` flattens.

/// Counts down from `left`, and says when it is dropped.
#[derive(Clone)]
struct Countdown {
    left: u32,
}

impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        self.left = self.left.checked_sub(1)?;
        Some(self.left)
    }
}

impl Drop for Countdown {
    fn drop(&mut self) {
        println!("drop countdown at {}", self.left);
    }
}

fn chained<J: Iterator<Item = u32>>(other: J) -> Vec<u32> {
    (10..12).chain(other).collect()
}

fn zipped<J: Iterator<Item = u32>>(other: J) -> Vec<(u32, u32)> {
    (10..20).zip(other).collect()
}

fn cycled<I: Iterator<Item = u32> + Clone>(iterator: I) -> Vec<u32> {
    iterator.cycle().take(5).collect()
}

pub fn main() {
    println!("{:?}", chained(Countdown { left: 2 }));
    println!("{:?}", chained(1..3));
    println!("{:?}", zipped(Countdown { left: 3 }));
    println!(
        "{:?}",
        (0..2).chain(Countdown { left: 2 }).collect::<Vec<_>>()
    );
    println!(
        "{:?}",
        (0..9).zip(Countdown { left: 2 }).collect::<Vec<_>>()
    );
    let flat: Vec<u32> = (1..4).flat_map(|left| Countdown { left }).collect();
    println!("{flat:?}");
    let nested: Vec<u32> = vec![Countdown { left: 1 }, Countdown { left: 2 }]
        .into_iter()
        .flatten()
        .collect();
    println!("{nested:?}");
    let mut partly = (1..4).flat_map(|left| Countdown { left });
    println!("{:?}", partly.next());
    let copy = partly.clone();
    println!(
        "{:?} {:?}",
        partly.collect::<Vec<_>>(),
        copy.collect::<Vec<_>>()
    );
    println!("{:?}", cycled(Countdown { left: 2 }));
    println!("{:?}", cycled([1, 2].into_iter()));
}
