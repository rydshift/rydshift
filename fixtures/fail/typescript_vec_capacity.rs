//@ backend: typescript
// A vector's capacity follows `RawVec`'s growth, which the TypeScript runtime does not keep yet:
// room asked for is granted and refused where Rust's is, and only reading the capacity is
// rejected.

pub fn room() -> usize {
    let mut held: Vec<u8> = Vec::with_capacity(1);
    held.reserve(3);
    held.capacity() //~ ERROR rydshift: the TypeScript back end does not translate a vector's capacity
}
