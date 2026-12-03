//@ flags: --islands
// A function with a need is reached through an export of an island. What it takes and gives
// crosses as itself or as bytes, and a function with a value that is neither, or one that
// cannot be reached through an export at all, has its need reported with why.

use std::cell::Cell;
use std::collections::HashMap;
use std::fmt::Debug;
use std::rc::Rc;

pub fn generic<T>(value: T) -> T {
    let _ = std::ptr::null::<u8>();
    //~^ ERROR rydshift: raw pointers need an island, and `generic` cannot be one: it is generic
    value
}

pub fn generic_over_a_constant<const N: usize>() -> u32 {
    std::ptr::null::<u8>().is_null() as u32
    //~^ ERROR rydshift: raw pointers need an island, and `generic_over_a_constant` cannot be one: it is generic
}

pub fn takes_a_closure(apply: impl Fn(u32) -> u32) -> u32 {
    apply(std::ptr::null::<u8>().is_null() as u32)
    //~^ ERROR rydshift: raw pointers need an island, and `takes_a_closure` cannot be one: it is generic
}

pub async fn asynchronous() -> u32 {
    std::ptr::null::<u8>().is_null() as u32
    //~^ ERROR rydshift: raw pointers need an island, and `asynchronous` cannot be one: it is `async`
}

pub fn takes_text_to_change(text: &mut str) {
    text.make_ascii_uppercase();
    let _ = std::ptr::null::<u8>();
    //~^ ERROR rydshift: raw pointers need an island, and `takes_text_to_change` cannot be one: its parameter `text` is a `&mut str`
}

pub fn takes_a_mutable_borrow_in_an_option(count: Option<&mut u32>) -> u32 {
    count.map_or(0, |count| *count) + std::ptr::null::<u8>().is_null() as u32
    //~^ ERROR rydshift: raw pointers need an island, and `takes_a_mutable_borrow_in_an_option` cannot be one: its parameter `count` is a `std::option::Option<&mut u32>`, and a `&mut u32` does not cross
}

pub fn takes_text_for_the_program(text: &'static str) -> u32 {
    text.len() as u32 + std::ptr::null::<u8>().is_null() as u32
    //~^ ERROR rydshift: raw pointers need an island, and `takes_text_for_the_program` cannot be one: its parameter `text` is a `&'static str`, which borrows for as long as the program runs
}

pub fn takes_a_function(apply: fn(u32) -> u32) -> u32 {
    apply(std::ptr::null::<u8>().is_null() as u32)
    //~^ ERROR rydshift: raw pointers need an island, and `takes_a_function` cannot be one: its parameter `apply` is a `fn(u32) -> u32`
}

pub fn takes_a_trait_object(shown: &dyn Debug) -> u32 {
    format!("{shown:?}").len() as u32 + std::ptr::null::<u8>().is_null() as u32
    //~^ ERROR rydshift: raw pointers need an island, and `takes_a_trait_object` cannot be one: its parameter `shown` is a `&dyn std::fmt::Debug`, and a `dyn std::fmt::Debug` does not cross
}

pub fn takes_a_map(counts: HashMap<String, u32>) -> u32 {
    counts.len() as u32 + std::ptr::null::<u8>().is_null() as u32
    //~^ ERROR rydshift: raw pointers need an island, and `takes_a_map` cannot be one: its parameter `counts` is a `std::collections::HashMap<std::string::String, u32>`
}

pub fn takes_a_cell(cell: &Cell<u32>) -> u32 {
    cell.get() + std::ptr::null::<u8>().is_null() as u32
    //~^ ERROR rydshift: raw pointers need an island, and `takes_a_cell` cannot be one: its parameter `cell` is a `&std::cell::Cell<u32>`, and a `std::cell::Cell<u32>` does not cross
}

pub fn takes_shared_counts(counts: Vec<Option<Rc<u8>>>) -> u32 {
    counts.len() as u32 + std::ptr::null::<u8>().is_null() as u32
    //~^ ERROR rydshift: raw pointers need an island, and `takes_shared_counts` cannot be one: its parameter `counts` is a `std::vec::Vec<std::option::Option<std::rc::Rc<u8>>>`, and a `std::rc::Rc<u8>` does not cross
}

pub fn takes_borrows_in_a_vector(texts: Vec<&str>) -> u32 {
    texts.len() as u32 + std::ptr::null::<u8>().is_null() as u32
    //~^ ERROR rydshift: raw pointers need an island, and `takes_borrows_in_a_vector` cannot be one: its parameter `texts` is a `std::vec::Vec<&str>`
}

pub fn takes_what_is_partly_borrowed(pair: (String, &str)) -> u32 {
    (pair.0.len() + pair.1.len()) as u32 + std::ptr::null::<u8>().is_null() as u32
    //~^ ERROR rydshift: raw pointers need an island, and `takes_what_is_partly_borrowed` cannot be one: its parameter `pair` is a `(std::string::String, &str)`, and a `std::string::String` is owned beside what is borrowed
}

pub fn gives_a_mutable_borrow(count: &u32) -> Option<&mut u32> {
    let _ = (count, std::ptr::null::<u8>());
    //~^ ERROR rydshift: raw pointers need an island, and `gives_a_mutable_borrow` cannot be one: it returns a `std::option::Option<&mut u32>`, and a `&mut u32` does not cross
    None
}

pub fn takes_nine(value: (u8, u8, u8, u8, u8, u8, u8, u8, u8)) -> u32 {
    u32::from(value.8) + std::ptr::null::<u8>().is_null() as u32
    //~^ ERROR rydshift: raw pointers need an island, and `takes_nine` cannot be one: its parameter `value` is a `(u8, u8, u8, u8, u8, u8, u8, u8, u8)`, which has more than eight fields
}

pub fn takes_a_pair_apart((left, right): (u32, &mut u32)) -> u32 {
    left + *right + std::ptr::null::<u8>().is_null() as u32
    //~^ ERROR rydshift: raw pointers need an island, and `takes_a_pair_apart` cannot be one: its parameter `argument0` is a `(u32, &mut u32)`, and a `&mut u32` does not cross
}

pub fn gives_a_boxed_object() -> Box<dyn Debug> {
    Box::new(std::ptr::null::<u8>().is_null() as usize)
    //~^ ERROR rydshift: raw pointers need an island, and `gives_a_boxed_object` cannot be one: it returns a `std::boxed::Box<(dyn std::fmt::Debug + 'static)>`, and a `(dyn std::fmt::Debug + 'static)` does not cross
}

pub fn never_returns() -> ! {
    panic!("{}", std::ptr::null::<u8>().is_null() as usize)
    //~^ ERROR rydshift: raw pointers need an island, and `never_returns` cannot be one: it returns a `!`
}

pub struct Guard;

impl Drop for Guard {
    fn drop(&mut self) {
        println!("dropped");
    }
}

pub fn takes_a_guard(guard: Guard) -> u32 {
    drop(guard);
    std::ptr::null::<u8>().is_null() as u32
    //~^ ERROR rydshift: raw pointers need an island, and `takes_a_guard` cannot be one: its parameter `guard` is a `Guard`, which has a destructor
}

pub struct Guarded {
    pub guards: Vec<Guard>,
}

pub fn takes_what_holds_guards(guarded: &Guarded) -> u32 {
    guarded.guards.len() as u32 + std::ptr::null::<u8>().is_null() as u32
    //~^ ERROR rydshift: raw pointers need an island, and `takes_what_holds_guards` cannot be one: its parameter `guarded` is a `&Guarded`, and a `Guard` has a destructor
}

pub struct Wrapper<T>(pub T);

pub fn takes_a_wrapper(wrapper: Wrapper<u8>) -> u32 {
    u32::from(wrapper.0) + std::ptr::null::<u8>().is_null() as u32
    //~^ ERROR rydshift: raw pointers need an island, and `takes_a_wrapper` cannot be one: its parameter `wrapper` is a `Wrapper<u8>`, which is generic
}

pub struct Chain {
    pub next: Option<Box<Chain>>,
}

pub fn takes_a_chain(chain: Chain) -> u32 {
    u32::from(chain.next.is_some()) + std::ptr::null::<u8>().is_null() as u32
    //~^ ERROR rydshift: raw pointers need an island, and `takes_a_chain` cannot be one: its parameter `chain` is a `Chain`, which holds itself
}

pub struct Meter {
    pub reading: u32,
}

impl Meter {
    pub fn poured(&mut self, into: &mut dyn std::fmt::Write) {
        let _ = write!(into, "{}", self.reading + std::ptr::null::<u8>().is_null() as u32);
        //~^ ERROR rydshift: raw pointers need an island, and `poured` cannot be one: its parameter `into` is a `&mut dyn std::fmt::Write`, and a `dyn std::fmt::Write` does not cross
    }
}

pub trait Measured {
    fn provided(&self) -> u32 {
        std::ptr::null::<u8>().is_null() as u32
        //~^ ERROR rydshift: raw pointers need an island, and `provided` cannot be one: it is a method its trait provides
    }
}

// What a trait's method takes or gives is a need of the method, said once, and the trait it is
// declared in is not resolved again for it.
pub trait Searched {
    /// # Safety
    /// The two pointers bound one allocation.
    unsafe fn find(&self, start: *const u8, end: *const u8) -> Option<usize>;
    //~^ ERROR rydshift: raw pointers need an island, and `find` cannot be one: it is a method its trait provides
    fn erased(&self) -> Option<*const ()> {
        //~^ ERROR rydshift: raw pointers need an island, and `erased` cannot be one: it is a method its trait provides
        None
    }
}

pub struct View<'text> {
    pub text: &'text str,
}

impl<'text> View<'text> {
    pub fn width() -> u32 {
        std::ptr::null::<u8>().is_null() as u32
        //~^ ERROR rydshift: raw pointers need an island, and `width` cannot be one: its impl names a type or a trait with a lifetime, or by a path that starts from its own module inside the name
    }
}

macro_rules! measured {
    ($name:ident) => {
        impl $name {
            pub fn from_a_macro() -> u32 {
                std::ptr::null::<u8>().is_null() as u32
                //~^ ERROR rydshift: raw pointers need an island, and `from_a_macro` cannot be one: its impl is written by a macro
            }
        }
    };
}

measured!(Meter);

// An impl written in the value of a constant is in no module the export could be written
// into, and its method can still be called from anywhere.
const _: () = {
    impl Meter {
        pub fn within() -> u32 {
            std::ptr::null::<u8>().is_null() as u32
            //~^ ERROR rydshift: raw pointers need an island, and `within` cannot be one: it is not declared directly in a module
        }
    }
};

pub static WIDTH: usize = std::ptr::null::<u8>().is_null() as usize;
//~^ ERROR rydshift: raw pointers need an island, and `WIDTH` cannot be one: it is not a function
