//! Drop glue run inside `Cell::set`, including cleanup of the replacement while unwinding from
//! the destructor of the value it replaced.

use std::cell::{Cell, RefCell, RefMut};

struct Loud {
    name: &'static str,
    panics: bool,
}

impl Loud {
    fn new(name: &'static str, panics: bool) -> Self {
        Self { name, panics }
    }
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.name);
        if self.panics {
            panic!("drop {} panics", self.name);
        }
    }
}

pub fn main() {
    let value = Cell::new(Loud::new("old", false));
    println!("set");
    value.set(Loud::new("new", false));
    println!("set done");

    let value = RefCell::new(3_u8);
    let capture = Loud::new("replace_with closure", false);
    let previous = value.replace_with(move |held| {
        let _ = &capture;
        held.saturating_add(1)
    });
    println!("replaced {previous} with {}", value.borrow());

    let value = RefCell::new((5_u8, 6_u8));
    let capture = Loud::new("ref mut map closure", false);
    let mapped = RefMut::map(value.borrow_mut(), move |held| {
        let _ = &capture;
        &mut held.1
    });
    println!("mapped {mapped}");
}

pub fn panic_case_cell_set_drops_replacement_as_old_unwinds() {
    let value = Cell::new(Loud::new("old panic", true));
    println!("set panic");
    value.set(Loud::new("new unwind", false));
}

pub fn panic_case_refcell_replace_with_drops_closure() {
    let value = RefCell::new(7_u8);
    let capture = Loud::new("replace_with panic closure", false);
    let _previous = value.replace_with(move |_held| {
        let _ = &capture;
        panic!("replace_with closure panics");
    });
}

pub fn panic_case_ref_mut_map_drops_closure() {
    let value = RefCell::new((8_u8, 9_u8));
    let capture = Loud::new("ref mut map panic closure", false);
    let _mapped: RefMut<'_, u8> = RefMut::map(value.borrow_mut(), move |_held| {
        let _ = &capture;
        panic!("ref mut map closure panics");
    });
}
