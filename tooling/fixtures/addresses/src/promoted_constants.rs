//! Borrows of constants that rustc promotes: `&CONSTANT`, a part of a constant and an element of
//! one, each lying in one place for its borrow however often it is made, in a function, a loop or
//! a closure; and parts of two temporaries a `let` keeps alive, which lie apart. No address is
//! printed: only what must hold of them.

use std::ptr;

#[derive(Clone, Copy)]
struct Corner {
    across: u16,
    down: u16,
}

impl Corner {
    const UNIT: Corner = Corner { across: 1, down: 1 };
}

#[derive(Clone, Copy)]
struct Frame {
    start: Corner,
    end: Corner,
}

const ORIGIN: Corner = Corner { across: 2, down: 3 };
const LIMIT: u16 = 9;
const FRAME: Frame = Frame {
    start: Corner { across: 4, down: 5 },
    end: Corner { across: 6, down: 7 },
};
const STEPS: [u16; 3] = [10, 20, 30];

fn origin() -> &'static Corner {
    &ORIGIN
}

fn limit() -> &'static u16 {
    &LIMIT
}

fn down() -> &'static u16 {
    &ORIGIN.down
}

fn end() -> &'static Corner {
    &FRAME.end
}

fn step() -> &'static u16 {
    &STEPS[1]
}

fn shown(value: &u16) -> String {
    format!("{value:p}")
}

fn same(addresses: &[usize]) -> bool {
    addresses.windows(2).all(|pair| pair.first() == pair.last())
}

/// A constant borrowed whole lies in one place for its borrow, which every call gives.
fn whole() {
    let first = limit();
    let second = limit();
    println!(
        "whole {} {} {} {}",
        ptr::eq(origin(), origin()),
        ptr::eq(first, second),
        shown(first) == shown(second),
        origin().across + *first
    );
}

/// A part of a constant lies in the constant its whole is promoted to.
fn parts() {
    let first = down();
    let second = down();
    println!(
        "parts {} {} {} {} {}",
        ptr::eq(first, second),
        shown(first) == shown(second),
        ptr::eq(end(), end()),
        ptr::eq(step(), step()),
        *first + end().down + *step() + FRAME.start.across
    );
}

/// The borrows of a loop's body and of a closure are each one place however often they run.
fn repeated() {
    let mut units = Vec::new();
    let mut parts = Vec::new();
    for _ in 0..3 {
        let unit: &Corner = &Corner::UNIT;
        units.push(ptr::from_ref(unit).addr());
        let across: &u16 = &Corner::UNIT.across;
        parts.push(ptr::from_ref(across).addr());
    }
    let lend = || &LIMIT;
    println!(
        "repeated {} {} {}",
        same(&units),
        same(&parts),
        ptr::eq(lend(), lend())
    );
}

fn made(across: u16) -> Corner {
    Corner {
        across,
        down: across,
    }
}

/// Two temporaries a `let` keeps alive at once lie apart, and so do their parts.
fn extended() {
    let first = &made(1).down;
    let second = &made(1).down;
    println!(
        "extended {} {} {}",
        ptr::eq(first, second),
        shown(first) == shown(second),
        *first + *second
    );
}

pub fn main() {
    whole();
    parts();
    repeated();
    extended();
}
