//! Covers: fixtures::drop_moves, fixtures::drop_operands, fixtures::drop_operand_panics.
//! Drops of values that are moved on some paths only: into a call, a branch, a match arm, a
//! short circuit, a loop, out of a parameter, one of two bindings, a late initialization; and of
//! operands that wait for a later operand that returns early, awaits or panics. An assignment
//! computes its new value before it drops the old one.

use std::future::ready;

use crate::kit::{Loud, made};

struct Pair {
    left: Loud,
    count: u32,
}

fn consume(value: Loud) {
    println!("consume {}", value.0);
}

fn take(value: Loud, count: u32) {
    println!("take {} {count}", value.0);
}

fn take_two(left: Loud, right: Loud, count: u32) {
    println!("take {} {} {count}", left.0, right.0);
}

fn take_borrowed(value: Loud, borrowed: &Loud, count: u32) {
    println!("take borrowed {} {} {count}", value.0, borrowed.0);
}

fn count(value: u32) -> u32 {
    println!("count {value}");
    value
}

fn chosen(value: u32) -> bool {
    println!("choose {value}");
    value > 1
}

fn boom() -> u32 {
    println!("boom");
    panic!("boom")
}

fn failing() -> Loud {
    println!("failing");
    panic!("no value")
}

fn fallible(fail: bool) -> Result<u32, String> {
    if fail {
        Err("failed".to_owned())
    } else {
        Ok(7)
    }
}

/// Every path moves the value or leaves it to the end of the scope.
fn paths(code: u32, flag: bool) {
    let value = Loud("branch");
    if flag {
        consume(value);
    }
    let value = Loud("matched");
    match code {
        0 => consume(value),
        1 => println!("one keeps {}", value.0),
        _ => {}
    }
    let value = Loud("short");
    let done = flag && {
        consume(value);
        true
    };
    let first = Loud("first of two");
    let second = if flag { first } else { Loud("fresh") };
    let late;
    if flag {
        late = Loud("late");
        println!("assigned {}", late.0);
    }
    println!("paths {code} {flag} {done} {}", second.0);
}

fn parameter(value: Loud, pass: bool) {
    if pass {
        consume(value);
    }
    println!("parameter end {pass}");
}

fn choose(flag: bool) -> Loud {
    let left = Loud("left");
    let right = Loud("right");
    if flag { left } else { right }
}

fn initialized_late(flag: bool) -> Loud {
    let value;
    if flag {
        value = Loud("late true");
        println!("true branch holds {}", value.0);
    } else {
        value = Loud("late false");
    }
    value
}

fn early(flag: bool) -> u32 {
    let value = Loud("early");
    if flag {
        return 1;
    }
    consume(value);
    2
}

fn loops() {
    for round in 0..3 {
        let value = Loud("loop");
        if round == 1 {
            consume(value);
            continue;
        }
        println!("kept {}", value.0);
    }
    let value = Loud("breaker");
    let mut round = 0;
    loop {
        round += 1;
        if round == 2 {
            consume(value);
            break;
        }
    }
    let mut value = Loud("zero");
    for name in ["one", "two"] {
        value = Loud(name);
        println!("now {}", value.0);
    }
    consume(value);
    value = Loud("after move");
    let pair = Pair {
        left: value,
        count: 2,
    };
    println!("pair {} {}", pair.left.0, pair.count);
}

fn operands(fail: bool) -> Result<u32, String> {
    let value = Loud("held");
    take(value, fallible(fail)?);
    take(made("temporary"), fallible(fail)?);
    take_borrowed(
        made("interleaved"),
        &made("interleaved temporary"),
        fallible(fail)?,
    );
    let pair = Pair {
        left: made("field"),
        count: fallible(fail)?,
    };
    println!("pair {} {}", pair.left.0, pair.count);
    Ok(1)
}

fn later_operands() {
    take_two(Loud("first"), Loud("second"), 1);
    let third = Loud("third");
    take_two(made("fourth"), third, count(2));
    take(made("computed"), if chosen(2) { 2 } else { 3 });
    take(made("computed other"), if chosen(0) { 4 } else { 5 });
}

fn overwrite(value: &mut Loud) {
    *value = made("through a reference");
}

fn assignments() {
    let mut value = made("old");
    println!("holding {}", value.0);
    value = made("new");
    let mut pair = Pair {
        left: made("inner"),
        count: 0,
    };
    pair.left = made("replacement");
    overwrite(&mut pair.left);
    overwrite(&mut value);
    println!("holding {} {}", value.0, pair.left.0);
}

pub async fn main() {
    for (code, flag) in [(0, true), (1, false), (2, false)] {
        paths(code, flag);
    }
    parameter(Loud("parameter"), true);
    parameter(Loud("parameter"), false);
    println!("chose {} {}", choose(true).0, choose(false).0);
    println!(
        "late {} {}",
        initialized_late(true).0,
        initialized_late(false).0
    );
    println!("early {} {}", early(true), early(false));
    loops();
    println!("{:?} {:?}", operands(false), operands(true));
    later_operands();
    take_borrowed(
        made("async operand"),
        &made("async temporary"),
        ready(9).await,
    );
    assignments();
    println!("end");
}

pub fn panic_case_moved_local() {
    let value = Loud("moved");
    let other = Loud("other");
    take(value, boom());
    println!("unreachable {}", other.0);
}

pub fn panic_case_two_held() {
    let _held = Loud("held");
    take_two(Loud("first"), made("second"), boom());
}

pub fn panic_case_interleaved() {
    take_borrowed(made("panic operand"), &made("panic temporary"), boom());
}

pub fn panic_case_computed() {
    let _held = Loud("held");
    take(made("made"), if chosen(2) { boom() } else { 1 });
}

pub fn panic_case_struct_field() {
    let pair = Pair {
        left: Loud("part"),
        count: boom(),
    };
    println!("unreachable {} {}", pair.left.0, pair.count);
}

pub fn panic_case_assigned_value() {
    let mut value = made("old");
    println!("holding {}", value.0);
    value = failing();
    println!("unreachable {}", value.0);
}
