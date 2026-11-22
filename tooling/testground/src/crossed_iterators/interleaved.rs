//! Two calls of generic code handing views of iterators of different closures, one that owns a
//! value with a destructor and one that owns nothing, whose forms meet at the same pair: the impl
//! giving a trait object holds the iterator as that iterator of the closure taken as a function,
//! the impl proving the bound of the object's method, over every iterator, as its view. The call
//! of the second runs inside the first, between the code handing the first its view and the first
//! crossing its iterator to the impl proving the bound, which consumes it and drops each closure.

use super::offset;

struct Loud(i32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

trait Consumes {
    fn consumed(self) -> i32;
}

impl<I: Iterator<Item = F>, F: Fn() -> i32> Consumes for I {
    fn consumed(self) -> i32 {
        self.map(|function| function()).sum()
    }
}

trait Consumers<T> {
    fn consume(&self, with: T) -> i32
    where
        T: Consumes;
}

struct Consumer;

impl<T> Consumers<T> for Consumer {
    fn consume(&self, with: T) -> i32
    where
        T: Consumes,
    {
        with.consumed()
    }
}

trait Consumed: Sized {
    fn consumer(&self) -> Box<dyn Consumers<Self>>;
}

impl<F: Fn() -> i32 + 'static> Consumed for std::vec::IntoIter<F> {
    fn consumer(&self) -> Box<dyn Consumers<Self>> {
        Box::new(Consumer)
    }
}

fn consumed_of<I, F>(items: I, first: F) -> (i32, i32)
where
    I: Iterator<Item = F> + Consumed + Consumes + 'static,
    F: Fn() -> i32 + 'static,
{
    let consumer = items.consumer();
    let called = first();
    (called, consumer.consume(items))
}

/// A closure that owns a `Loud`, and, where it is handed a `nested` base, consumes an iterator of
/// closures that own nothing by `consumed_of` as it is called.
fn loud(value: i32, nested: Option<i32>) -> impl Fn() -> i32 + 'static {
    let held = Loud(value);
    move || {
        if let Some(base) = nested {
            let (called, consumed) = consumed_of(
                vec![offset(base, 1), offset(base, 2)].into_iter(),
                offset(base, 3),
            );
            println!("nested {called} {consumed}");
        }
        held.0
    }
}

pub(super) fn interleaved_crossings() {
    println!(
        "{:?}",
        consumed_of(
            vec![loud(180, None), loud(181, None)].into_iter(),
            loud(182, Some(190))
        )
    );
}
