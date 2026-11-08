//! `UnsafeCell` through its safe methods: made, read back, changed through `get_mut` and
//! `from_mut`, defaulted, written by `Debug`, dropped with what it holds, and holding a trait
//! object behind a box.

use std::cell::UnsafeCell;

pub trait Named {
    fn name(&self) -> String;
}

struct Loud(&'static str);

impl Named for Loud {
    fn name(&self) -> String {
        self.0.to_uppercase()
    }
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn unsafe_cells() {
    let mut cell = UnsafeCell::new(41_u8);
    *cell.get_mut() += 1;
    println!(
        "{} {:?} {:#?}",
        cell.into_inner(),
        UnsafeCell::new(3_u8),
        UnsafeCell::new("x")
    );
    let mut number = 7_u16;
    let viewed = UnsafeCell::from_mut(&mut number);
    *viewed.get_mut() *= 3;
    println!("{number}");
    let made: UnsafeCell<Vec<u8>> = UnsafeCell::default();
    println!("{:?}", made.into_inner());
    let loud = UnsafeCell::new(Loud("held"));
    println!("made {}", loud.into_inner().0);
    {
        let _dropped = UnsafeCell::new(Loud("scoped"));
        println!("in scope");
    }
    let mut named: Box<UnsafeCell<dyn Named>> = Box::new(UnsafeCell::new(Loud("boxed")));
    println!("{}", named.get_mut().name());
}

pub fn main() {
    unsafe_cells();
    println!("end");
}
