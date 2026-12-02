//! A crate's code reaches the items of the crates it depends on, of two crates one of which
//! depends on the other: their functions, types, statics and trait impls, the generic code of
//! one with the dictionaries of this crate's types and the layouts of what it sorts, and the
//! destructors of their values, a function of one named as that crate's generated code names
//! an impl, and their types' constructors handed as functions.

use std::cmp::Ordering;
use std::hint::black_box;

use fixtures_dependency::{Named, Reading, base_greeting, describe_all, impl0, loud_pair};
use fixtures_dependency_base::shapes::Shape;
use fixtures_dependency_base::{
    Counter, Describe, GREETING, Loud, checked_divide, largest, ranked,
};

struct Local(u8);

/// Says which of its values it compares.
#[derive(Debug, PartialEq, Eq)]
struct Shown(u8);

impl PartialOrd for Shown {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Shown {
    fn cmp(&self, other: &Self) -> Ordering {
        println!("cmp {} {}", self.0, other.0);
        self.0.cmp(&other.0)
    }
}

/// Ranks pairs built from `T` through the dependency, which needs the layout of pairs of those
/// and positions.
fn ranked_marked<T: Ord>(items: Vec<T>) -> Vec<(T, char)> {
    ranked(items.into_iter().map(|item| (item, 'x')).collect())
}

impl Describe for Local {
    fn describe(&self) -> String {
        format!("local {}", self.0)
    }
}

pub fn main() {
    println!("{GREETING}");
    println!("{}", base_greeting());
    let mut counter = Counter::new();
    counter.bump();
    println!("count {}", counter.bump());
    println!("largest {:?}", largest(&[3, 9, 4]));
    println!("largest {:?}", largest(&[1.5, 0.5]));
    let named = Named {
        name: "ann".to_owned(),
    };
    println!("{} / {}", named.describe(), named.shout());
    println!("{}", impl0());
    println!("{:?}", describe_all(&[Local(1), Local(2)]));
    println!("{}", Local(3).shout());
    {
        let (left, right) = loud_pair(1, 2);
        println!("pair {} {}", left.0, right.0);
    }
    let shapes = [Shape::Circle { radius: 1.0 }, Shape::Square { side: 2.0 }];
    for shape in &shapes {
        println!("{shape} {:.2}", shape.area());
    }
    let _held = Loud(9);
    println!("divided {}", checked_divide(9, black_box(3)));
    let shown = |values: &[u8]| {
        values
            .iter()
            .map(|value| Shown(*value))
            .collect::<Vec<Shown>>()
    };
    println!("{:?}", ranked(shown(&[4, 1, 3, 1, 2])));
    println!("{:?}", ranked_marked(shown(&[2, 5, 1])));
    let louds: Vec<Loud> = [4, 5].into_iter().map(Loud).collect();
    println!("{} louds", louds.len());
    drop(louds);
    let readings: Vec<Reading> = [3_i16, -1]
        .into_iter()
        .map(Reading::Celsius)
        .chain([Reading::Missing])
        .collect();
    println!("{readings:?}");
    println!("end");
}

pub fn panic_case_divide_by_zero() {
    let _held = Loud(4);
    println!("{}", checked_divide(1, black_box(0)));
}
