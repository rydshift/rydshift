//@ backend: typescript
//@ flags: --islands
// A generic function with a need cannot be an island function, so what calls it is set aside
// in its place, and the function is compiled into the island with it. A public one of the
// package is named by the program's own code, which instantiates nothing, and a generic method
// of a trait's impl is reached through the trait, by no name a caller can be set aside for: each
// says so. A caller that can be an island function is one.

fn spawned<T: Send + 'static>(value: T) {
    let _ = std::thread::spawn(move || drop(value));
}

pub fn handed_on<U: Send + 'static>(value: U) {
    //~^ ERROR rydshift: `handed_on` is set aside with what it calls, which needs an island, and it cannot be an island function: it is generic
    spawned(value);
}

pub trait Handed {
    fn hand<U: Send + 'static>(&self, value: U);
}

pub struct Hands;

impl Handed for Hands {
    fn hand<U: Send + 'static>(&self, value: U) {
        //~^ ERROR rydshift: `hand` is set aside with what it calls, which needs an island, and it cannot be an island function: it is generic
        spawned(value);
    }
}

pub fn called_plainly() -> u32 {
    spawned(7_u32);
    handed_on(8_u32);
    7
}
