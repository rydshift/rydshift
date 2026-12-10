//@ flags: --islands
// An `Rc` or an `Arc` crosses to an island as one allocation the program and the island share,
// each side with a copy of its value. A value that may change through a shared reference would
// part from the other side's copy, and so would an allocation shared inside it; and the elements
// of a slice the side that does not drop it lets go of run no destructor of the program's there.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

/// Says as it drops.
pub struct Noisy(pub u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("dropping {}", self.0);
    }
}

pub fn counted(shared: Arc<Cell<u32>>) -> u32 {
    let pointer = (&raw const shared).wrapping_add(0);
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `counted` cannot be one: its parameter `shared` is a `std::sync::Arc<std::cell::Cell<u32>>`, and a `std::cell::Cell<u32>` is shared by the program and the island, and may change through a shared reference, which the other side's copy would not
    unsafe { (*pointer).get() }
}

pub fn nested(shared: Arc<Vec<Rc<u8>>>) -> usize {
    let pointer = (&raw const shared).wrapping_add(0);
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `nested` cannot be one: its parameter `shared` is a `std::sync::Arc<std::vec::Vec<std::rc::Rc<u8>>>`, and a `std::rc::Rc<u8>` is inside a value the program and the island share, whose copy on each side would hold it
    unsafe { (&*pointer).len() }
}

pub fn noisy(shared: Rc<[Noisy]>) -> usize {
    let pointer = (&raw const shared).wrapping_add(0);
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `noisy` cannot be one: its parameter `shared` is a `std::rc::Rc<[Noisy]>`, and a `Noisy` is an element of a slice the program and the island share, and has a destructor of the program's, which each side's copy would run
    unsafe { (&*pointer).len() }
}

pub fn main() {
    println!("{}", counted(Arc::new(Cell::new(1))));
    println!("{}", nested(Arc::new(vec![Rc::new(3)])));
    println!("{}", noisy(Rc::from(vec![Noisy(4)])));
}
