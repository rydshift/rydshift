// An error leaves its module out of the crate, and with it every module that names an item of
// that one: the build fails with the error alone, and nothing is said of what named the items.

mod failing {
    pub struct Kept(pub u32);

    pub fn process() -> u32 {
        std::process::id()
        //~^ ERROR rydshift: `std::process::id` is not supported
    }
}

pub fn uses_function() -> u32 {
    failing::process()
}

pub fn uses_type(kept: failing::Kept) -> u32 {
    kept.0
}
