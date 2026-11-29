//! A `BuildHasher` bound can fix the hasher its witness makes.

use std::collections::hash_map::{DefaultHasher, RandomState};
use std::hash::{BuildHasher, Hasher};

struct NoisyHasher(&'static str);

impl Hasher for NoisyHasher {
    fn finish(&self) -> u64 {
        0
    }

    fn write(&mut self, _bytes: &[u8]) {}
}

impl Drop for NoisyHasher {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Maker;

impl BuildHasher for Maker {
    type Hasher = NoisyHasher;

    fn build_hasher(&self) -> Self::Hasher {
        NoisyHasher("custom hasher")
    }
}

fn fixed<State>(_state: State)
where
    State: BuildHasher<Hasher = DefaultHasher>,
{
    println!("fixed hasher");
}

fn same<State: BuildHasher>(hasher: State::Hasher) -> State::Hasher {
    hasher
}

fn consume<State: BuildHasher>(_hasher: State::Hasher) {
    println!("consume hasher");
}

fn finish<State: BuildHasher>(hasher: State::Hasher) -> u64 {
    hasher.finish()
}

pub fn main() {
    fixed(RandomState::new());
    let _ = same::<RandomState>(DefaultHasher::new());
    println!("projected hasher");
    consume::<Maker>(Maker.build_hasher());
    println!("finish {}", finish::<Maker>(Maker.build_hasher()));
}
