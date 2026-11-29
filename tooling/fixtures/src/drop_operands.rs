//! Values with drop glue while they are operands: one that waits for a later operand is dropped
//! when that operand returns early or panics, last made first and ahead of the locals, and an
//! assignment computes its new value before it drops the old one.

use std::future::ready;

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Pair {
    left: Noisy,
    count: u32,
}

struct Holder {
    inner: Noisy,
}

fn make(name: &'static str) -> Noisy {
    println!("make {name}");
    Noisy(name)
}

fn boom() -> u32 {
    println!("boom");
    panic!("boom")
}

fn failing() -> Noisy {
    println!("failing");
    panic!("no value")
}

fn count(value: u32) -> u32 {
    println!("count {value}");
    value
}

fn take(value: Noisy, count: u32) {
    println!("take {} {count}", value.0);
}

fn take_two(left: Noisy, right: Noisy, count: u32) {
    println!("take {} {} {count}", left.0, right.0);
}

fn take_borrowed(value: Noisy, borrowed: &Noisy, count: u32) {
    println!("take borrowed {} {} {count}", value.0, borrowed.0);
}

fn fallible(fail: bool) -> Result<u32, String> {
    if fail {
        Err("failed".to_string())
    } else {
        Ok(7)
    }
}

fn early_return(fail: bool) -> Result<u32, String> {
    let value = Noisy("held");
    take(value, fallible(fail)?);
    take(make("temporary"), fallible(fail)?);
    let pair = Pair {
        left: make("field"),
        count: fallible(fail)?,
    };
    println!("pair {} {}", pair.left.0, pair.count);
    Ok(1)
}

fn later_operands_complete() {
    let first = Noisy("first");
    let second = Noisy("second");
    take_two(first, second, 1);
    let third = Noisy("third");
    take_two(make("fourth"), third, count(2));
    let limit = Pair {
        left: make("limit"),
        count: 3,
    };
    take(make("fifth"), limit.count);
}

fn interleaved_early_return(fail: bool) -> Result<(), String> {
    take_borrowed(
        make("interleaved operand"),
        &make("interleaved temporary"),
        fallible(fail)?,
    );
    Ok(())
}

async fn awaited_operand() {
    take_borrowed(
        make("async operand"),
        &make("async temporary"),
        ready(9).await,
    );
}

fn assignments() {
    let mut value = make("old");
    println!("holding {}", value.0);
    value = make("new");
    println!("holding {}", value.0);
    let mut holder = Holder {
        inner: make("inner"),
    };
    holder.inner = make("replacement");
    println!("holding {}", holder.inner.0);
    replace(&mut holder);
    println!("holding {}", holder.inner.0);
    overwrite(&mut value);
    println!("holding {}", value.0);
}

fn replace(holder: &mut Holder) {
    holder.inner = make("through a field");
}

fn overwrite(value: &mut Noisy) {
    *value = make("through a reference");
}

pub async fn main() {
    println!("{:?}", early_return(false));
    println!("{:?}", early_return(true));
    println!("interleaved {:?}", interleaved_early_return(true));
    println!("interleaved {:?}", interleaved_early_return(false));
    later_operands_complete();
    awaited_operand().await;
    assignments();
    println!("end");
}

pub fn panic_case_moved_local() {
    let value = Noisy("moved");
    let other = Noisy("other");
    take(value, boom());
    println!("unreachable {}", other.0);
}

pub fn panic_case_temporary() {
    let other = Noisy("other");
    take(make("temporary"), boom());
    println!("unreachable {}", other.0);
}

pub fn panic_case_two_held() {
    let first = Noisy("first");
    take_two(first, make("second"), boom());
}

pub fn panic_case_interleaved_temporary() {
    take_borrowed(make("panic operand"), &make("panic temporary"), boom());
}

pub fn panic_case_struct_field() {
    let part = Noisy("part");
    let pair = Pair {
        left: part,
        count: boom(),
    };
    println!("unreachable {} {}", pair.left.0, pair.count);
}

pub fn panic_case_assigned_value() {
    let mut value = make("old");
    println!("holding {}", value.0);
    value = failing();
    println!("unreachable {}", value.0);
}
