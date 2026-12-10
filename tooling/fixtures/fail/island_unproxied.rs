//@ flags: --islands
// A generic function with a need is an island function where a proxy can stand for each of its
// slots: its type parameters, and each associated type a slot's bounds leave to the program's
// impl. Where none can, its need is reported with why, at the parameter the slot belongs to: an
// associated type whose bounds ask for it again, which no finite set of proxies stands for, an
// associated type bounded as no proxy can be, an async function trait, a parameter no argument
// names beside an `impl Trait`, which the export can neither name nor have inferred, and a trait
// whose method returns an `impl Trait`, whose type no proxy's impl states.

pub trait Chain {
    type Next: Chain;
    fn depth(&self) -> u32;
}

pub fn deepest<Linked: Chain>(value: &Linked) -> u32 {
    value.depth() + std::ptr::null::<u8>().wrapping_add(0).is_null() as u32
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `deepest` cannot be one: it is generic, and its type parameter `Linked` is bound by `crate::Chain`, whose associated type `Next` is bound by `crate::Chain`, whose associated type `Next` is bound by it again, so no finite set of proxies stands for it
}

pub trait Measured {
    const SIZE: u32;
}

pub trait Maker {
    type Made: Measured;
    fn make(&self) -> Self::Made;
}

pub fn made<Making: Maker>(maker: &Making) -> u32 {
    let _ = maker.make();
    std::ptr::null::<u8>().wrapping_add(0).is_null() as u32
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `made` cannot be one: it is generic, and its type parameter `Making` is bound by `crate::Maker`, whose associated type `Made` is bound by `crate::Measured`, whose associated constant `SIZE` an impl states before any value exists
}

pub fn awaited<Waiting: AsyncFn() -> u32>(waiting: &Waiting) -> u32 {
    let _ = waiting;
    std::ptr::null::<u8>().wrapping_add(0).is_null() as u32
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `awaited` cannot be one: it is generic, and its type parameter `Waiting` is bound by the function trait `std::ops::AsyncFn`
}

pub fn defaulted<Fresh: Default + PartialEq>(scale: impl Into<u32>) -> bool {
    let _ = scale.into();
    Fresh::default() == Fresh::default() && std::ptr::null::<u8>().wrapping_add(0).is_null()
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `defaulted` cannot be one: it is generic, and its type parameter `Fresh` is named by none of its arguments, and another is an `impl Trait` in an argument's place, so the export can neither name it nor infer it
}

pub trait Rings {
    fn rings(&self) -> impl Iterator<Item = u32>;
}

pub fn ring_count<Holding: Rings>(holding: &Holding) -> usize {
    holding.rings().count() + std::ptr::null::<u8>().wrapping_add(0).is_null() as usize
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `ring_count` cannot be one: it is generic, and its type parameter `Holding` is bound by `crate::Rings`, whose method `rings` returns an `impl Trait`, whose type an impl leaves unnamed and no proxy states
}
