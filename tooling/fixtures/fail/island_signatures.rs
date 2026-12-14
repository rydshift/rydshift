//@ flags: --islands
// A function with a need is reached through an export of an island. What it takes and gives
// crosses as itself or as bytes, and a function with a value that is neither, or one that
// cannot be reached through an export at all, has its need reported with why.

use std::cell::Cell;
use std::fmt::Debug;
use std::ptr::NonNull;

pub fn generic_over_a_constant<const N: usize>() -> u32 {
    std::ptr::null::<u8>().wrapping_add(0).is_null() as u32
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `generic_over_a_constant` cannot be one: it is generic
}

pub async fn asynchronous() -> u32 {
    std::ptr::null::<u8>().wrapping_add(0).is_null() as u32
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `asynchronous` cannot be one: it is `async`
}

pub fn takes_a_function(apply: fn(u32) -> u32) -> u32 {
    apply(std::ptr::null::<u8>().wrapping_add(0).is_null() as u32)
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `takes_a_function` cannot be one: its parameter `apply` is a `fn(u32) -> u32`
}

pub fn takes_a_trait_object(shown: &dyn Debug) -> u32 {
    format!("{shown:?}").len() as u32 + std::ptr::null::<u8>().wrapping_add(0).is_null() as u32
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `takes_a_trait_object` cannot be one: its parameter `shown` is a `&dyn std::fmt::Debug`, and a `dyn std::fmt::Debug` does not cross
}

pub fn takes_a_cell(cell: &Cell<u32>) -> u32 {
    cell.get() + std::ptr::null::<u8>().wrapping_add(0).is_null() as u32
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `takes_a_cell` cannot be one: its parameter `cell` is a `&std::cell::Cell<u32>`, and a `std::cell::Cell<u32>` does not cross
}

pub fn gives_a_mutable_borrow(count: &u32) -> Option<&mut u32> {
    let _ = (count, std::ptr::null::<u8>().wrapping_add(0));
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `gives_a_mutable_borrow` cannot be one: it returns a `std::option::Option<&mut u32>`, and a `&mut u32` does not cross
    None
}

pub fn gives_a_boxed_object() -> Box<dyn Debug> {
    Box::new(std::ptr::null::<u8>().wrapping_add(0).is_null() as usize)
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `gives_a_boxed_object` cannot be one: it returns a `std::boxed::Box<(dyn std::fmt::Debug + 'static)>`, and a `(dyn std::fmt::Debug + 'static)` does not cross
}

pub fn never_returns() -> ! {
    panic!("{}", std::ptr::null::<u8>().wrapping_add(0).is_null() as usize)
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `never_returns` cannot be one: it returns a `!`
}

pub struct Meter {
    pub reading: u32,
}

impl Meter {
    pub fn poured(&mut self, into: &mut dyn std::fmt::Write) {
        let _ = write!(into, "{}", self.reading + std::ptr::null::<u8>().wrapping_add(0).is_null() as u32);
        //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `poured` cannot be one: its parameter `into` is a `&mut dyn std::fmt::Write`, and a `dyn std::fmt::Write` does not cross
    }
}

pub trait Measured {
    fn provided(&self) -> u32 {
        std::ptr::null::<u8>().wrapping_add(0).is_null() as u32
        //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `provided` cannot be one: it is a method its trait provides
    }
}

// What a trait's method takes or gives is a need of the method, said once, and the trait it is
// declared in is not resolved again for it.
pub trait Searched {
    /// # Safety
    /// The two pointers bound one allocation.
    unsafe fn find(&self, start: NonNull<u8>, end: NonNull<u8>) -> Option<usize>;
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `find` cannot be one: it is a method its trait provides
    fn erased(&self) -> Option<NonNull<()>> {
        //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `erased` cannot be one: it is a method its trait provides
        None
    }
}

pub struct Wrapper<T>(pub T);

pub struct Inner;

impl Wrapper<self::Inner> {
    pub fn width() -> u32 {
        std::ptr::null::<u8>().wrapping_add(0).is_null() as u32
        //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `width` cannot be one: its impl names a type or a trait by a path that starts from its own module inside the name
    }
}

// An impl a macro wrote is named by the path rustc gives its type, which here passes through a
// module its own module cannot name.
pub mod gauges {
    mod inner {
        pub struct Gauge;
    }

    pub use inner::Gauge;
}

macro_rules! gauged {
    () => {
        impl gauges::Gauge {
            pub fn from_a_macro() -> u32 {
                std::ptr::null::<u8>().wrapping_add(0).is_null() as u32
                //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `from_a_macro` cannot be one: its impl is written by a macro
            }
        }
    };
}

gauged!();

// An impl written in the value of a constant is in no module the export could be written
// into, and its method can still be called from anywhere.
pub static WIDTH: usize = std::ptr::null::<u8>().wrapping_add(0).is_null() as usize;
//~^ ERROR rydshift: memory accesses through raw pointers need an island, and `WIDTH` cannot be one: it is not a function
