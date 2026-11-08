//! Covers: fixtures::partial_moves, fixtures::drop_array_moves, fixtures::drop_destructuring,
//! fixtures::param_pattern_drops.
//! Values taken apart: a field, a tuple element or an array element moves on its own and the
//! rest drops where the whole would have; a pattern of a `let`, a `match`, an or-pattern, a
//! `for` loop or a parameter binds parts, which drop before what is left of the value;
//! parameters drop from the last to the first.

use std::hint::black_box;

use crate::kit::{Loud, Tick};

struct Pair {
    left: Loud,
    right: Loud,
}

struct Nested {
    pair: Pair,
    extra: Loud,
}

enum Slot {
    Full(Loud, Loud),
    Empty,
}

fn pair(left: &'static str, right: &'static str) -> Pair {
    Pair {
        left: Loud(left),
        right: Loud(right),
    }
}

fn ticked(start: u8) -> Vec<(Tick, Tick)> {
    (0..3)
        .map(|step| (Tick(start + step * 2), Tick(start + step * 2 + 1)))
        .collect()
}

fn consume(value: Loud) {
    println!("consume {}", value.0);
}

fn fields(flag: bool) {
    let moved = pair("field left", "field right");
    consume(moved.left);
    let conditional = pair("conditional left", "conditional right");
    if flag {
        consume(conditional.right);
    }
    let nested = Nested {
        pair: pair("nested left", "nested right"),
        extra: Loud("nested extra"),
    };
    let taken = nested.pair.right;
    let tuple = (Loud("tuple zero"), Loud("tuple one"), Loud("tuple two"));
    let middle = tuple.1;
    println!("took {} {} kept {}", taken.0, middle.0, nested.extra.0);
    let Pair { left, .. } = pair("pattern left", "pattern right");
    let Pair {
        left: whole_left,
        right,
    } = pair("whole left", "whole right");
    println!("bound {} {} {}", left.0, whole_left.0, right.0);
    let mut reassigned = pair("reassign left", "reassign right");
    consume(reassigned.left);
    reassigned.left = Loud("reassign new");
    println!("end fields {flag}");
}

fn matches(slot: Option<Loud>, result: Result<Loud, Loud>, full: Slot) {
    match slot {
        Some(inner) => println!("some {}", inner.0),
        None => println!("none"),
    }
    match result {
        Ok(value) => println!("ok {}", value.0),
        Err(_) => println!("err kept"),
    }
    let second = match &full {
        Slot::Full(_, second) => second.0,
        Slot::Empty => "nothing",
    };
    match full {
        Slot::Full(first, _) => println!("first {} second {second}", first.0),
        Slot::Empty => println!("empty"),
    }
    println!("end matches");
}

fn arrays() {
    let [first, second] = [Tick(1), Tick(2)];
    let [front, ..] = [Tick(3), Tick(4), Tick(5)];
    let [.., last] = [Tick(6), Tick(7), Tick(8)];
    println!("took {} {} {} {}", first.0, second.0, front.0, last.0);
    let [first, middle @ .., last] = [Tick(9), Tick(10), Tick(11), Tick(12)];
    println!(
        "took {}, {} in the middle, and {}",
        first.0,
        middle.len(),
        last.0
    );
    let [(left, _), ..] = [(Tick(13), Tick(14)), (Tick(15), Tick(16))];
    println!("took {}", left.0);
    match [Tick(17), Tick(18), Tick(19)] {
        [Tick(0), ..] => println!("starts at zero"),
        [_, middle, _] => println!("middle {}", middle.0),
    }
    for pair in [
        (Some(Tick(20)), Some(Tick(21))),
        (None, Some(Tick(22))),
        (None, None),
    ] {
        match pair {
            (Some(kept), _) | (None, Some(kept)) => println!("kept {}", kept.0),
            (None, None) => println!("none"),
        }
    }
    let nested = (Some(Tick(23)), (Some(Tick(24)), Tick(25)));
    if let (Some(first), (Some(_), _)) | (None, (Some(first), _)) = nested {
        println!("first {}", first.0);
    }
    println!("end arrays");
}

fn loops() -> Option<u8> {
    for (left, right) in ticked(30) {
        if left.0 == 32 {
            println!("break at {}", left.0);
            break;
        }
        println!("pair {} {}", left.0, right.0);
    }
    for (left, _) in ticked(40) {
        println!("left {}", left.0);
    }
    nothing_bound(vec![Tick(50), Tick(51)]);
    for Pair { left, .. } in [
        pair("for left one", "for right one"),
        pair("for left two", "for right two"),
    ] {
        println!("struct left {}", left.0);
    }
    let mut kept = Vec::new();
    for (left, right) in ticked(60) {
        kept.push(right);
        println!("moved on {}", left.0);
    }
    drop(kept);
    for (ref left, right) in ticked(70) {
        println!("referenced {} {}", left.0, right.0);
    }
    for (left @ Tick(_), _) in ticked(80) {
        println!("bound at {}", left.0);
    }
    for whole @ (_, _) in ticked(90) {
        println!("whole {} {}", whole.0.0, whole.1.0);
    }
    for (left, right) in ticked(100) {
        if left.0 == 102 {
            continue;
        }
        println!("continued {} {}", left.0, right.0);
    }
    'outer: for (left, _) in ticked(110) {
        for (inner, _) in ticked(left.0 + 10) {
            if inner.0 == 124 {
                println!("break outer at {}", inner.0);
                break 'outer;
            }
        }
    }
    let lefts: Vec<Tick> = ticked(130).into_iter().map(|(left, _)| left).collect();
    drop(lefts);
    for (left, _) in ticked(140) {
        if left.0 == 142 {
            return Some(left.0);
        }
    }
    None
}

fn nothing_bound(values: Vec<Tick>) {
    for _ in values {
        println!("iteration");
    }
}

fn questioned(floor: u8) -> Option<u8> {
    let mut total = 0;
    for (left, right) in ticked(150) {
        let above = left.0.checked_sub(floor)?;
        println!("questioned {above} {}", right.0);
        total += above;
    }
    Some(total)
}

fn parameters((first, _): (Tick, Tick), (_, second): (Tick, Tick)) {
    println!("parameters {} {}", first.0, second.0);
}

fn spread(first: Loud, (bound, _): (Loud, Loud), last: Loud) {
    println!("spread {} {} {}", first.0, bound.0, last.0);
}

fn both((left, right): (Loud, Loud)) {
    println!("both {} {}", left.0, right.0);
}

fn kept((value, _): (Loud, u32)) -> Loud {
    value
}

fn struct_parameter(Pair { left, .. }: Pair, after: Loud) -> &'static str {
    println!("struct parameter {} {}", left.0, after.0);
    left.0
}

struct Tally(u8);

impl Tally {
    fn method(&self, (left, _): (Tick, Tick), last: Tick) -> u8 {
        println!("method {} {} {}", self.0, left.0, last.0);
        self.0 + left.0
    }

    fn associated(Pair { right, .. }: Pair, (_, second): (Tick, Tick)) -> &'static str {
        println!("associated {} {}", right.0, second.0);
        right.0
    }
}

pub fn main() {
    fields(true);
    fields(false);
    matches(
        Some(Loud("option")),
        Ok(Loud("ok")),
        Slot::Full(Loud("slot zero"), Loud("slot one")),
    );
    matches(None, Err(Loud("err")), Slot::Empty);
    if let Some(inner) = Some(Loud("if let")) {
        println!("if let {}", inner.0);
    }
    arrays();
    println!("loops {:?}", loops());
    println!("questioned {:?} {:?}", questioned(151), questioned(150));
    parameters((Tick(0), Tick(1)), (Tick(2), Tick(3)));
    spread(
        Loud("spread first"),
        (Loud("spread bound"), Loud("spread rest")),
        Loud("spread last"),
    );
    both((Loud("both left"), Loud("both right")));
    println!("returned {}", kept((Loud("kept"), 7)).0);
    for (index, item) in vec![Tick(170), Tick(171)].into_iter().enumerate() {
        if index == 1 {
            break;
        }
        println!("item {index} {}", item.0);
    }
    println!(
        "returned {}",
        struct_parameter(pair("parameter left", "parameter right"), Loud("after"))
    );
    let closure = |(left, _): (Tick, Tick), last: Tick| println!("closure {} {}", left.0, last.0);
    closure((Tick(160), Tick(161)), Tick(162));
    println!(
        "returned {}",
        Tally(1).method((Tick(163), Tick(164)), Tick(165))
    );
    println!(
        "returned {}",
        Tally::associated(
            pair("associated left", "associated right"),
            (Tick(166), Tick(167))
        )
    );
    println!("end");
}

pub fn panic_case_after_partial_move() {
    let Pair { left, .. } = pair("panic left", "panic right");
    let [first, ..] = [Tick(26), Tick(27), Tick(28)];
    println!("panicking with {} {}", left.0, first.0);
    panic!("panic after partial moves");
}

fn checked(index: usize, (left, _): (Tick, Tick)) -> u8 {
    let values = [1, 2];
    left.0 + values[index]
}

pub fn panic_case_parameter_body() {
    println!("{}", checked(black_box(5), (Tick(1), Tick(2))));
}

pub fn panic_case_loop_body() {
    let values = [0u8; 2];
    for (left, _) in ticked(90) {
        println!("left {}", left.0 + values[usize::from(left.0 - 90)]);
    }
}
