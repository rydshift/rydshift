//! Covers: fixtures::opaque_trait_returns.
//! A trait's method that gives an `impl Trait`: required and given by each impl, provided with a
//! default an impl keeps or replaces, generic over a type of its own, and giving two at once;
//! each called on a type that is known and through a bound alone.

use std::fmt::Display;

trait Rings {
    fn rings(&self) -> impl Iterator<Item = u32>;

    /// The rings' labels, each shown, unless an impl says otherwise.
    fn labels(&self) -> impl Iterator<Item = String> {
        self.rings().map(|ring| format!("ring {ring}"))
    }

    /// `value` as many times as there are rings.
    fn repeated<Value: Clone>(&self, value: Value) -> impl Iterator<Item = Value> {
        let count = self.rings().count();
        std::iter::repeat_n(value, count)
    }

    /// What the rings are called, and their widths.
    fn described(&self) -> (impl Display, impl Iterator<Item = u8>);
}

struct Tree {
    age: u32,
}

impl Rings for Tree {
    fn rings(&self) -> impl Iterator<Item = u32> {
        1..=self.age
    }

    fn described(&self) -> (impl Display, impl Iterator<Item = u8>) {
        ("tree", [3u8, 1, 4].into_iter().skip(1))
    }
}

struct Planet;

impl Rings for Planet {
    fn rings(&self) -> impl Iterator<Item = u32> {
        vec![7, 9].into_iter()
    }

    fn labels(&self) -> impl Iterator<Item = String> {
        ["inner", "outer"].into_iter().map(str::to_owned)
    }

    fn described(&self) -> (impl Display, impl Iterator<Item = u8>) {
        (7.5f64, std::iter::once(200u8))
    }
}

/// Everything a holder of rings gives, known only by its bound.
fn surveyed<Holding: Rings>(holding: &Holding) -> String {
    let rings: Vec<u32> = holding.rings().collect();
    let labels: Vec<String> = holding.labels().collect();
    let repeated: Vec<char> = holding.repeated('x').collect();
    let (name, widths) = holding.described();
    let widths: Vec<u8> = widths.collect();
    format!("{rings:?} {labels:?} {repeated:?} {name} {widths:?}")
}

pub fn main() {
    let tree = Tree { age: 2 };
    println!("{}", surveyed(&tree));
    println!("{}", surveyed(&Planet));
    // Called on the type itself, each gives what its impl wrote.
    println!("{}", tree.rings().sum::<u32>());
    println!("{:?}", Planet.labels().collect::<Vec<_>>());
    println!("{:?}", Planet.repeated(5u8).collect::<Vec<_>>());
    let (name, widths) = Planet.described();
    println!("{name} {}", widths.count());
}
