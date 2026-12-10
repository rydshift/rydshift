//@ flags: --islands
// A reference an island gives back to an error trait object, or to an `io::Error`, keeps the
// error where the island holds it, which a reference into what the island was lent for the
// call alone outlives.

use std::error::Error;
use std::io;

pub fn cause(error: &io::Error) -> Option<&(dyn Error + 'static)> {
    let _ = std::ptr::null::<u8>().wrapping_add(0);
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `cause` cannot be one: it returns a `std::option::Option<&(dyn std::error::Error + 'static)>`, and a `&dyn std::error::Error` stays in the island, and may borrow a parameter the island holds for the call alone
    error.source()
}

pub fn first(errors: &[io::Error]) -> Option<&io::Error> {
    let _ = std::ptr::null::<u8>().wrapping_add(0);
    //~^ ERROR rydshift: memory accesses through raw pointers need an island
    errors.first()
}
