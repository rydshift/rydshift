//@ backend: typescript
//@ flags: --islands
// A generic function with a need cannot be an island function, so what calls it is set aside
// in its place, and the function is compiled into the island with it. A caller that cannot be
// an island function either, having no need of its own, says so; one that can is one.

fn spawned<T: Send + 'static>(value: T) {
    let _ = std::thread::spawn(move || drop(value));
}

pub fn handed_on<U: Send + 'static>(value: U) {
    //~^ ERROR rydshift: `handed_on` is set aside with what it calls, which needs an island, and it cannot be an island function: it is generic
    spawned(value);
}

pub fn called_plainly() -> u32 {
    spawned(7_u32);
    7
}
