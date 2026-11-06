//@ backend: typescript
// A string's capacity follows `RawVec<u8>`'s growth, which TypeScript does not keep: room asked
// for is granted and refused where Rust's is, and only reading the capacity is rejected.

pub fn room() -> usize {
    let mut held = String::with_capacity(3);
    held.reserve(3);
    held.capacity() //~ ERROR rydshift: the TypeScript back end does not translate a string's capacity
}
