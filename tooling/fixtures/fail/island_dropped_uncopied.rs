//@ flags: --islands
// A value of a type generic over what it holds stays in the island where the type holds a raw
// pointer. Where the type is `Copy` at some instances, the program frees each of their values
// when nothing reaches it, so a value of an instance with drop glue would be dropped then too,
// not where Rust drops it.

/// An address beside a value of any type.
#[derive(Clone, Copy)]
pub struct Pair<T> {
    at: *mut u8,
    value: T,
}

impl<T> Pair<T> {
    /// What it holds beside the address.
    pub fn value(&self) -> &T {
        &self.value
    }
}

/// Says when it is dropped.
pub struct Noisy;

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop noisy");
    }
}

pub fn noisy_pair() -> Pair<Noisy> {
    let pair: Pair<Noisy> = Pair {
        at: std::ptr::null_mut::<u8>().wrapping_add(0),
        //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `noisy_pair` cannot be one: it returns a `Pair<Noisy>`, which stays in the island and is dropped where Rust drops it, while the values of its type's `Copy` instances are freed when nothing reaches them
        value: Noisy,
    };
    assert!(pair.at.is_null());
    pair
}
