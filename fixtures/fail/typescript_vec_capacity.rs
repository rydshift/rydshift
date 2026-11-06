//@ backend: typescript
// A vector's capacity follows `RawVec`'s growth, which the TypeScript runtime does not keep yet.

pub fn room() -> usize {
    let mut held: Vec<u8> = Vec::new();
    held.reserve(3); //~ ERROR rydshift: the TypeScript back end does not translate a vector's capacity
    held.capacity() //~ ERROR rydshift: the TypeScript back end does not translate a vector's capacity
}
