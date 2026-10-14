// A function written inside another cannot be named from outside it, so a need in it sets
// aside the function around it too. A function that is set aside is never resolved: the
// `spawn` in each one below would be an error if it were, and only the last is reported.

pub fn directly() -> usize {
    std::thread::spawn(|| 1);
    fn inner() -> usize {
        std::mem::align_of::<u64>()
        //~^ ERROR rydshift: Rust code too complex to compile without wasm (memory layout queries)
    }
    inner()
}

pub fn through_a_closure() -> usize {
    std::thread::spawn(|| 1);
    let measure = || {
        fn inner() -> usize {
            std::mem::align_of::<u32>()
            //~^ ERROR rydshift: Rust code too complex to compile without wasm (memory layout queries)
        }
        inner()
    };
    measure()
}

pub async fn in_an_async_function() -> usize {
    std::thread::spawn(|| 1);
    fn inner() -> usize {
        std::mem::align_of::<u16>()
        //~^ ERROR rydshift: Rust code too complex to compile without wasm (memory layout queries)
    }
    inner()
}

pub struct Meter;

impl Meter {
    pub fn in_a_method(&self) -> usize {
        std::thread::spawn(|| 1);
        fn inner() -> usize {
            std::mem::align_of::<u8>()
            //~^ ERROR rydshift: Rust code too complex to compile without wasm (memory layout queries)
        }
        inner()
    }
}

pub fn two_levels_down() -> usize {
    std::thread::spawn(|| 1);
    fn middle() -> usize {
        fn inner() -> usize {
            std::mem::size_of::<u64>()
            //~^ ERROR rydshift: Rust code too complex to compile without wasm (memory layout queries)
        }
        inner()
    }
    middle()
}

pub fn with_no_need() -> usize {
    std::thread::spawn(|| 1);
    //~^ ERROR rydshift: `std::thread::functions::spawn` is not supported
    //~^^ ERROR rydshift: the type `std::thread::JoinHandle<i32>` is not supported
    7
}
