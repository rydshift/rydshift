//@ backend: typescript
//@ flags: --islands
// A generic function with a need is an island function where a proxy can stand for each of its
// type parameters; where one cannot, what calls it is set aside in its place, and the function
// is compiled into the island with it. A public one of the package is named by the program's
// own code, and a generic method of a trait's impl is reached through the trait, by no name a
// caller can be set aside for: each says why no proxy stands for its parameter. A caller that
// can be an island function is one. `Send` is no reason: a proxy is sent as its entry is.

fn spawned<T: Copy + Send + 'static>(value: T) {
    let _ = std::thread::spawn(move || value);
}

pub fn handed_on<U: Copy + Send + 'static>(value: U) {
    //~^ ERROR rydshift: `handed_on` is set aside with what it calls, which needs an island, and it cannot be an island function: it is generic, and its type parameter `U` is bound by `Copy`, and a value of the program's is dropped by the program
    spawned(value);
}

pub trait Handed {
    fn hand<U: Copy + Send + 'static>(&self, value: U);
}

pub struct Hands;

impl Handed for Hands {
    fn hand<U: Copy + Send + 'static>(&self, value: U) {
        //~^ ERROR rydshift: `hand` is set aside with what it calls, which needs an island, and it cannot be an island function: it is generic, and its type parameter `U` is bound by `Copy`, and a value of the program's is dropped by the program
        spawned(value);
    }
}

pub fn called_plainly() -> u32 {
    spawned(7_u32);
    handed_on(|| ());
    7
}
