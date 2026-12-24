//! Covers: fixtures_addresses::promoted_constants.
//! Borrows of constants rustc promotes, whole, of a part and of an element, each one place however
//! often it is made, in a function, a loop or a closure; and parts of two temporaries a `let` keeps
//! alive, which lie apart.

use std::ptr;

#[derive(Clone, Copy)]
struct Corner {
    across: u16,
    down: u16,
}

const ORIGIN: Corner = Corner { across: 2, down: 3 };
const STEPS: [u16; 3] = [10, 20, 30];

fn origin() -> &'static Corner {
    &ORIGIN
}

fn down() -> &'static u16 {
    &ORIGIN.down
}

fn step() -> &'static u16 {
    &STEPS[1]
}

fn made(across: u16) -> Corner {
    Corner {
        across,
        down: across,
    }
}

pub fn main() {
    println!(
        "constants {} {} {} {}",
        ptr::eq(origin(), origin()),
        ptr::eq(down(), down()),
        ptr::eq(step(), step()),
        origin().across + *down() + *step()
    );
    let mut wholes = Vec::new();
    for _ in 0..3 {
        let whole: &Corner = &ORIGIN;
        wholes.push(ptr::from_ref(whole).addr());
    }
    let lend = || &ORIGIN.across;
    println!(
        "repeated {} {}",
        wholes.windows(2).all(|pair| pair.first() == pair.last()),
        ptr::eq(lend(), lend())
    );
    let first = &made(1).down;
    let second = &made(1).down;
    println!("extended {} {}", ptr::eq(first, second), *first + *second);
}
