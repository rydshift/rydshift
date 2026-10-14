//@ flags: --wasm
// A function with a need is reached through an export of an island, which takes and gives
// one value of the machine each way. One that cannot be reached so has its need reported,
// with why it cannot.

pub fn generic<T>(value: T) -> T {
    let _ = std::mem::size_of::<T>();
    //~^ ERROR rydshift: memory layout queries need an island, and `generic` cannot be one: it is generic
    value
}

pub fn generic_over_a_constant<const N: usize>() -> u32 {
    std::mem::size_of::<[u8; N]>() as u32
    //~^ ERROR rydshift: memory layout queries need an island, and `generic_over_a_constant` cannot be one: it is generic
}

pub async fn asynchronous() -> u32 {
    std::mem::size_of::<u32>() as u32
    //~^ ERROR rydshift: memory layout queries need an island, and `asynchronous` cannot be one: it is `async`
}

pub fn takes_text(input: &str) -> u32 {
    std::mem::size_of_val(input) as u32
    //~^ ERROR rydshift: memory layout queries need an island, and `takes_text` cannot be one: its parameter `input` is a `&str`
}

pub fn takes_a_pair((left, right): (u32, u32)) -> u32 {
    left + right + std::mem::size_of::<u32>() as u32
    //~^ ERROR rydshift: memory layout queries need an island, and `takes_a_pair` cannot be one: its parameter `argument0` is a `(u32, u32)`
}

pub fn takes_a_wide_integer(value: u128) -> u32 {
    value as u32 + std::mem::size_of::<u128>() as u32
    //~^ ERROR rydshift: memory layout queries need an island, and `takes_a_wide_integer` cannot be one: its parameter `value` is a `u128`
}

pub fn gives_text() -> String {
    std::mem::size_of::<u32>().to_string()
    //~^ ERROR rydshift: memory layout queries need an island, and `gives_text` cannot be one: it returns a `std::string::String`
}

pub fn gives_an_option() -> Option<u32> {
    Some(std::mem::size_of::<u32>() as u32)
    //~^ ERROR rydshift: memory layout queries need an island, and `gives_an_option` cannot be one: it returns a `std::option::Option<u32>`
}

pub fn never_returns() -> ! {
    panic!("{}", std::mem::size_of::<u32>())
    //~^ ERROR rydshift: memory layout queries need an island, and `never_returns` cannot be one: it returns a `!`
}

pub struct Meter;

impl Meter {
    pub fn method(&self) -> u32 {
        std::mem::size_of::<u32>() as u32
        //~^ ERROR rydshift: memory layout queries need an island, and `method` cannot be one: it is a method
    }

    pub fn associated() -> u32 {
        std::mem::size_of::<u16>() as u32
        //~^ ERROR rydshift: memory layout queries need an island, and `associated` cannot be one: it is a method
    }
}

pub trait Measured {
    fn provided(&self) -> u32 {
        std::mem::size_of::<u8>() as u32
        //~^ ERROR rydshift: memory layout queries need an island, and `provided` cannot be one: it is a method
    }
}

pub static WIDTH: usize = std::mem::size_of::<u32>();
//~^ ERROR rydshift: memory layout queries need an island, and `WIDTH` cannot be one: it is not a function
