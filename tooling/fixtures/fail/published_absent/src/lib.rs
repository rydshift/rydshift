// A crate built against a published translation of its dependency that does not have an item the
// crate reaches. The item has a need, which this build sets aside for its island and the build
// that published the package could not, so only the registry's entry says it is missing; and the
// dependency is built here with other settings than it was published with, so its crate has
// another key. What reaches the item is then set aside for the crate's own island, which holds
// the dependency as rustc compiles it; a cell does not cross, so it cannot hold `first`.

use std::cell::Cell;

pub fn first(asked: &Cell<u8>) -> u8 { //~ ERROR rydshift: `first` is set aside with what it calls, which needs an island, and it cannot be an island function: its parameter `asked` is a `&std::cell::Cell<u8>`, and a `std::cell::Cell<u8>` does not cross
    asked.set(asked.get().wrapping_add(1));
    fixtures_dependency_base::first_byte(&[7])
}

pub fn greeting() -> &'static str {
    fixtures_dependency_base::GREETING
}
