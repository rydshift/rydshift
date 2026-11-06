//@ backend: typescript
// A string's capacity follows `RawVec<u8>`'s growth, which TypeScript does not keep.

pub fn room() -> usize {
    let _ = String::with_capacity(3); //~ ERROR rydshift: the TypeScript back end does not translate a string's capacity
    let mut held = String::new();
    held.reserve(3); //~ ERROR rydshift: the TypeScript back end does not translate a string's capacity
    held.capacity() //~ ERROR rydshift: the TypeScript back end does not translate a string's capacity
}
