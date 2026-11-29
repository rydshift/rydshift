//! Ownership and cleanup performed by expressions outside standard-library calls.

use std::future::ready;

struct Loud(&'static str);

struct Pair(Loud, Loud);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn boxed_array_as_slice() {
    let boxed: Box<[Loud]> = Box::new([Loud("boxed first"), Loud("boxed second")]);
    println!("boxed length {}", boxed.len());
}

fn moved_temporary_parts() {
    let (tuple_moved, ref tuple_borrowed) = (Loud("tuple moved"), Loud("tuple borrowed"));
    read_loud(tuple_borrowed);
    drop(tuple_moved);

    let Pair(struct_moved, ref struct_borrowed) =
        Pair(Loud("struct moved"), Loud("struct borrowed"));
    read_loud(struct_borrowed);
    drop(struct_moved);

    let [array_moved, ref array_borrowed] = [Loud("array moved"), Loud("array borrowed")];
    read_loud(array_borrowed);
    drop(array_moved);
}

fn read_loud(value: &Loud) {
    println!("read {}", value.0);
}

fn read_pinned(value: std::pin::Pin<&mut Loud>) {
    println!("read pinned {}", value.0);
}

fn panic_pinned(value: std::pin::Pin<&mut Loud>) {
    println!("panic pinned {}", value.0);
    panic!("panic in pinned call");
}

fn super_let_temporary_scope() {
    read_pinned(std::pin::pin!(Loud("super let")));
    println!("after super let");
}

async fn async_temporaries() {
    read_loud(&Loud("async statement"));
    let borrowed = &Loud("async ready");
    ready(()).await;
    read_loud(borrowed);
}

async fn panicking_temporary() {
    let borrowed = &Loud("async panic");
    ready(()).await;
    read_loud(borrowed);
    panic!("panic with async temporary");
}

pub async fn main() {
    boxed_array_as_slice();
    moved_temporary_parts();
    super_let_temporary_scope();
    async_temporaries().await;
}

pub async fn panic_case_async_temporary() {
    panicking_temporary().await;
}

pub fn panic_case_super_let_cleanup() {
    panic_pinned(std::pin::pin!(Loud("super let panic")));
}
