//@ backend: typescript
//@ flags: --islands
// A `usize` is as wide as a pointer of what it is compiled for, and an island is compiled
// for a target of its own: a value of it would not be the same value on the other side.

pub fn gives_a_size() -> usize {
    std::mem::size_of::<u32>()
    //~^ ERROR rydshift: memory layout queries need an island, and `gives_a_size` cannot be one: a `usize` is 64 bits where the crate is analysed and 32 in the island
}

pub fn takes_an_offset(offset: isize) -> u32 {
    offset as u32 + std::mem::align_of::<u32>() as u32
    //~^ ERROR rydshift: memory layout queries need an island, and `takes_an_offset` cannot be one: a `isize` is 64 bits where the crate is analysed and 32 in the island
}

pub fn takes_sizes(sizes: Vec<(u8, usize)>) -> u32 {
    sizes.len() as u32 + std::mem::align_of::<u32>() as u32
    //~^ ERROR rydshift: memory layout queries need an island, and `takes_sizes` cannot be one: a `usize` is 64 bits where the crate is analysed and 32 in the island
}

pub struct Span {
    pub start: isize,
    pub length: u32,
}

pub fn takes_a_span(span: &Span) -> u32 {
    span.length + std::mem::align_of::<u32>() as u32
    //~^ ERROR rydshift: memory layout queries need an island, and `takes_a_span` cannot be one: a `isize` is 64 bits where the crate is analysed and 32 in the island
}
