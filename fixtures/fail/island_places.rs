//@ flags: --islands
// The export of an island function is written into the module that declares the function.
// A function declared where nothing can be written, or where writing would move the code
// around it, cannot be an island.

// A function written in the value of a constant goes with the constant, as one written in
// a function goes with the function, and a constant is not a function.
pub const WIDTH: u32 = {
    const fn in_a_constant() -> u32 {
        std::mem::size_of::<u32>() as u32
        //~^ ERROR rydshift: memory layout queries need an island, and `WIDTH` cannot be one: it is not a function
    }
    in_a_constant()
};

macro_rules! module {
    ($name:ident) => {
        pub mod $name {
            pub fn in_a_module_from_a_macro() -> u32 {
                std::mem::size_of::<u16>() as u32
                //~^ ERROR rydshift: memory layout queries need an island, and `in_a_module_from_a_macro` cannot be one: the module it is declared in is written by a macro
            }
        }
    };
}

module!(expanded);

#[rustfmt::skip]
pub mod crowded { pub fn before_more_code() -> u32 { std::mem::size_of::<u8>() as u32 } } pub fn after() {}
//~^ ERROR rydshift: memory layout queries need an island, and `before_more_code` cannot be one: the closing brace of the module it is declared in has code after it on the same line

#[track_caller]
pub fn asks_for_its_caller() -> u32 {
    std::panic::Location::caller().line() + std::mem::size_of::<u32>() as u32
    //~^ ERROR rydshift: memory layout queries need an island, and `asks_for_its_caller` cannot be one: it is `#[track_caller]`
}
