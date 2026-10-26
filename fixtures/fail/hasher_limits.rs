//@ backend: typescript
// A hasher of the crate's reaches generic code as the runtime's wrapper of it, which forwards
// to its impl. Generic code that could make one of its own, hold it otherwise than as a hasher,
// or give it back would hold the wrapper where it holds the crate's value.

use std::hash::Hasher;

#[derive(Default)]
struct Counting(u64);

impl Hasher for Counting {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        self.0 += bytes.len() as u64;
    }
}

fn fresh<H: Hasher + Default>(seed: &mut H) -> u64 {
    seed.write_u8(1);
    H::default().finish()
}

fn returned<H: Hasher>(hasher: H) -> H {
    hasher
}

fn listed<H: Hasher>(hashers: &mut [H]) -> usize {
    hashers.len()
}

pub fn handed() -> u64 {
    let mut counting = Counting::default();
    let made = fresh(&mut counting);
    //~^ ERROR rydshift: a hasher of the crate's is handed to generic code only as a hasher, borrowed or by itself, and never given back
    let back = returned(Counting::default());
    //~^ ERROR rydshift: a hasher of the crate's is handed to generic code only as a hasher, borrowed or by itself, and never given back
    let mut many = [Counting::default()];
    let count = listed(&mut many);
    //~^ ERROR rydshift: a hasher of the crate's is handed to generic code only as a hasher, borrowed or by itself, and never given back
    made + back.finish() + count as u64
}

// A map hashes with the hasher `build_hasher` makes, as the trait's `hash_one` does: one of the
// crate's own is not what the map would call.
#[derive(Default)]
struct Overriding;

impl std::hash::BuildHasher for Overriding {
    //~^ ERROR rydshift: a `BuildHasher` that writes its own `hash_one` is not supported
    type Hasher = Counting;

    fn build_hasher(&self) -> Counting {
        Counting(0)
    }

    fn hash_one<T: std::hash::Hash>(&self, value: T) -> u64 {
        let mut hasher = self.build_hasher();
        value.hash(&mut hasher);
        hasher.finish() + 1
    }
}

pub fn overridden() -> usize {
    let map: std::collections::HashMap<u8, u8, Overriding> = std::collections::HashMap::default();
    map.len()
}
