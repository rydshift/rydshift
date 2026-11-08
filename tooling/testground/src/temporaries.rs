//! Covers: fixtures::temporary_scopes, fixtures::temporary_drops, fixtures::drop_scopes,
//! fixtures::ownership_outside_calls.
//! Where a scope ends and what it drops: a statement, a condition, an `if let` scrutinee, a
//! match scrutinee, a tail, a `let` that extends its temporary, a block, a loop body left by
//! `break` and `continue`, a return, `?`, an `.await`, and a struct after its own `Drop`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::future::ready;
use std::num::ParseIntError;
use std::pin::{Pin, pin};

use crate::kit::{Loud, made};

struct Pair(Loud, Loud);

/// Fields drop after the struct's own `Drop`, in declaration order.
struct Tagged {
    label: &'static str,
    first: Loud,
    second: Loud,
}

impl Drop for Tagged {
    fn drop(&mut self) {
        println!("drop tagged {}", self.label);
    }
}

fn borrows_in_conditions(items: &RefCell<Vec<i32>>, cache: &RefCell<HashMap<String, i32>>) {
    if items.borrow().is_empty() {
        items.borrow_mut().push(1);
    }
    while items.borrow().len() < 3 {
        let next = items.borrow().last().copied().unwrap_or(0) + 1;
        items.borrow_mut().push(next);
    }
    let push = |value: i32| items.borrow_mut().push(value);
    push(7);
    let length = || items.borrow().len();
    let total = match length() {
        0 => -1,
        _ => items.borrow().iter().sum(),
    };
    println!("borrows {total} {:?}", items.borrow());
    cache.borrow_mut().insert("a".to_owned(), 1);
    println!(
        "question {:?} {:?}",
        cached(cache, "a"),
        cached(cache, "zz")
    );
    println!(
        "found {} {}",
        find_or_push(items, 2),
        find_or_push(items, 9)
    );
}

fn cached(cache: &RefCell<HashMap<String, i32>>, key: &str) -> Option<i32> {
    let found = cache.borrow().get(key).copied()?;
    cache.borrow_mut().insert(format!("{key}!"), found + 1);
    Some(found)
}

fn find_or_push(items: &RefCell<Vec<i32>>, wanted: i32) -> bool {
    for index in 0..3 {
        if items.borrow().get(index).copied() == Some(wanted) {
            return true;
        }
    }
    items.borrow_mut().push(wanted);
    false
}

fn tail() -> usize {
    let local = Loud("tail local");
    println!("holding {}", local.0);
    made("tail").name().len()
}

fn early(flag: bool) -> usize {
    let guard = Loud("guard");
    let length = if flag {
        return made("returned").name().len() + guard.0.len();
    } else {
        made("else").name().len()
    };
    println!("early continues");
    length
}

fn looped() {
    for round in 0..4 {
        let each = Loud("each");
        if made("looped").longer(round + 4) {
            continue;
        }
        if round == 2 {
            println!("break past {}", each.0);
            break;
        }
    }
}

fn if_let(present: bool) {
    if let Some(found) = made("found").checked(present) {
        println!("found {found}");
    } else {
        println!("nothing found");
    }
    println!("after if let");
}

fn scrutinee(flag: bool) -> &'static str {
    match made("scrutinee") {
        Loud(name) if flag => name,
        _ => "other",
    }
}

fn conditions(limit: usize) {
    if made("left").longer(limit) && made("right").longer(limit) {
        println!("both longer than {limit}");
    }
    let mut rounds = 0;
    while made("while").longer(limit + rounds) {
        rounds += 3;
    }
    match made("matched").name().len() {
        7 => println!("seven"),
        _ => println!("other length"),
    }
}

fn fallible(input: &str) -> Result<i32, ParseIntError> {
    let guard = Loud("fallible");
    let value = input.parse::<i32>()?;
    println!("parsed {value} under {}", guard.0);
    Ok(value)
}

fn statements() {
    let kept = &made("extended");
    let total = made("outer").name().len() + made("inner").name().len();
    println!("{} {total} {}", kept.0, made("argument").name());
    let name = made("field").0;
    println!(
        "read {name} picked {} {}",
        scrutinee(true),
        scrutinee(false)
    );
    let _ = made("ignored");
    made("statement");
    let (first, _) = (Loud("tuple first"), Loud("tuple second"));
    let value = Loud("first binding");
    println!("holding {}", value.0);
    let value = Loud("second binding");
    println!("holding {} {}", first.0, value.0);
    let tagged = Tagged {
        label: "tag",
        first: Loud("first field"),
        second: Loud("second field"),
    };
    println!("tagged {} {}", tagged.first.0, tagged.second.0);
}

fn parts() {
    let boxed: Box<[Loud]> = Box::new([Loud("boxed first"), Loud("boxed second")]);
    println!("boxed length {}", boxed.len());
    let (moved, ref borrowed) = (Loud("tuple moved"), Loud("tuple borrowed"));
    println!("read {}", borrowed.0);
    drop(moved);
    let Pair(moved, ref borrowed) = Pair(Loud("struct moved"), Loud("struct borrowed"));
    println!("read {}", borrowed.0);
    drop(moved);
    let [moved, ref borrowed] = [Loud("array moved"), Loud("array borrowed")];
    println!("read {}", borrowed.0);
    drop(moved);
    read_pinned(pin!(Loud("super let")));
    println!("after super let");
}

fn read_pinned(value: Pin<&mut Loud>) {
    println!("read pinned {}", value.0);
}

async fn across_await() {
    println!("read {}", Loud("async statement").0);
    let borrowed = &Loud("async extended");
    ready(()).await;
    println!("read {}", borrowed.0);
}

pub async fn main() {
    let items = RefCell::new(Vec::new());
    borrows_in_conditions(&items, &RefCell::new(HashMap::new()));
    println!("tail {} early {} {}", tail(), early(true), early(false));
    looped();
    if_let(true);
    if_let(false);
    conditions(3);
    conditions(9);
    println!(
        "fallible {} {}",
        fallible("12").is_ok(),
        fallible("x").is_ok()
    );
    statements();
    parts();
    across_await().await;
}

fn boom() -> usize {
    println!("boom");
    panic!("boom")
}

pub fn panic_case_later_operand() {
    let held = Loud("held");
    println!("{}", made("panics").name().len() + boom() + held.0.len());
}

fn panic_pinned(value: Pin<&mut Loud>) {
    println!("panic pinned {}", value.0);
    panic!("panic in pinned call");
}

pub fn panic_case_super_let() {
    panic_pinned(pin!(Loud("super let panic")));
}

pub async fn panic_case_across_await() {
    let borrowed = &Loud("async panic");
    ready(()).await;
    println!("read {}", borrowed.0);
    panic!("panic with async temporary");
}
