//@ backend: typescript
//@ flags: --islands
// A generic function with a need is an island function where a proxy can stand for each of its
// type parameters; where one cannot, what calls it is set aside in its place, and the function
// is compiled into the island with it. A public one of the package is named by the program's
// own code, and a generic method of a trait's impl is reached through the trait, by no name a
// caller can be set aside for: each says why no proxy stands for its parameter. A caller that
// can be an island function is one. `Send` is no reason: a proxy is sent as its entry is.

/// What states its width before any value of it exists, which no proxy can say for a value.
pub trait Widened {
    const WIDTH: u32;
}

#[derive(Clone, Copy)]
pub struct Wide;

impl Widened for Wide {
    const WIDTH: u32 = 4;
}

/// Reads a copy of `value` back through a pointer offset by nothing, arithmetic only an island
/// does. No proxy stands for `T`, whose width an impl states, so its callers are set aside.
fn reread<T: Copy + Send + Widened + 'static>(value: T) -> T {
    let pointer = &raw const value;
    // SAFETY: `pointer` points at `value`, which outlives the read, and an offset of nothing
    // stays at it.
    unsafe { pointer.add(0).read() }
}

pub fn handed_on<U: Copy + Send + Widened + 'static>(value: U) -> u32 {
    //~^ ERROR rydshift: `handed_on` is set aside with what it calls, which needs an island, and it cannot be an island function: it is generic, and its type parameter `U` is bound by `crate::Widened`, whose associated constant `WIDTH` an impl states before any value exists
    let _ = reread(value);
    U::WIDTH
}

pub trait Handed {
    fn hand<U: Copy + Send + Widened + 'static>(&self, value: U) -> u32;
}

pub struct Hands;

impl Handed for Hands {
    fn hand<U: Copy + Send + Widened + 'static>(&self, value: U) -> u32 {
        //~^ ERROR rydshift: `hand` is set aside with what it calls, which needs an island, and it cannot be an island function: it is generic, and its type parameter `U` is bound by `crate::Widened`, whose associated constant `WIDTH` an impl states before any value exists
        let _ = reread(value);
        U::WIDTH
    }
}

pub fn called_plainly() -> u32 {
    let _ = reread(Wide);
    handed_on(Wide) + Hands.hand(Wide)
}
