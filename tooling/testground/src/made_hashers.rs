//! Covers: fixtures::hasher_makers.
//! A trait object whose trait has `BuildHasher` as a supertrait: at a hasher the trait binds, at
//! one the object fixes, through another trait, called, handed to generic code, made the object of
//! the supertrait and keying a map.

use std::collections::HashMap;
use std::hash::{BuildHasher, DefaultHasher, Hash, Hasher, RandomState};
use std::rc::Rc;

/// A hasher that says what reaches it, and when it is dropped.
struct Told {
    seed: u64,
    written: u64,
}

impl Hasher for Told {
    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.written = self.written.wrapping_mul(31).wrapping_add(u64::from(*byte));
        }
    }

    fn finish(&self) -> u64 {
        self.written ^ self.seed
    }
}

impl Drop for Told {
    fn drop(&mut self) {
        println!("drop told {}", self.seed);
    }
}

trait Maker: BuildHasher {
    fn name(&self) -> String;
}

trait Seeded: BuildHasher<Hasher = Told> {
    fn seed(&self) -> u64;
}

trait Outer: Seeded {
    fn twice(&self) -> u64 {
        self.seed() * 2
    }
}

#[derive(Clone)]
struct Seed(u64);

impl BuildHasher for Seed {
    type Hasher = Told;

    fn build_hasher(&self) -> Told {
        println!("build {}", self.0);
        Told {
            seed: self.0,
            written: 0,
        }
    }
}

impl Maker for Seed {
    fn name(&self) -> String {
        format!("seed {}", self.0)
    }
}

impl Seeded for Seed {
    fn seed(&self) -> u64 {
        self.0
    }
}

impl Outer for Seed {}

impl Maker for RandomState {
    fn name(&self) -> String {
        "random".to_owned()
    }
}

/// A map's `BuildHasher` that makes its hashers by an object's.
struct Through<'maker>(&'maker dyn Maker<Hasher = Told>);

impl BuildHasher for Through<'_> {
    type Hasher = Told;

    fn build_hasher(&self) -> Told {
        self.0.build_hasher()
    }
}

#[expect(
    clippy::manual_hash_one,
    reason = "the hasher the object makes is used and dropped by generic code"
)]
fn hashed<Made: BuildHasher + ?Sized>(maker: &Made, value: &str) -> u64 {
    let mut hasher = maker.build_hasher();
    value.hash(&mut hasher);
    hasher.finish()
}

fn named<Made: Maker + ?Sized>(maker: &Made, value: &str) -> String {
    format!("{} {}", maker.name(), hashed(maker, value))
}

pub fn main() {
    let seeded: Box<dyn Seeded> = Box::new(Seed(3));
    let mut hasher = seeded.build_hasher();
    7u8.hash(&mut hasher);
    println!("{} {}", seeded.seed(), hasher.finish());
    drop(hasher);
    println!("{}", hashed(&*seeded, "direct"));

    let maker: &dyn Maker<Hasher = Told> = &Seed(5);
    println!("{}", named(maker, "generic"));
    let plain: &dyn BuildHasher<Hasher = Told> = maker;
    println!("{}", hashed(plain, "generic"));

    let outer: Rc<dyn Outer> = Rc::new(Seed(8));
    println!("{} {}", outer.twice(), hashed(&*outer, "outer"));
    let upcast: Rc<dyn Seeded> = outer;
    println!("{} {}", upcast.seed(), hashed(&*upcast, "outer"));

    let random: Box<dyn Maker<Hasher = DefaultHasher>> = Box::new(RandomState::new());
    println!(
        "{} {}",
        random.name(),
        hashed(&*random, "same") == hashed(&*random, "same")
    );

    let mut map = HashMap::with_hasher(Through(maker));
    map.insert("one", 1);
    println!("{:?} {}", map.get("one"), map.hasher().0.name());
}
