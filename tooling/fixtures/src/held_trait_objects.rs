//! A trait object held in a struct of the crate: unsized through the struct, behind a box, a
//! reference or a shared pointer, its other fields beside it.

use std::error::Error;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

pub trait Show {
    fn show(&self) -> String;
}

impl Show for u8 {
    fn show(&self) -> String {
        format!("u8 {self}")
    }
}

struct Loud(&'static str);

impl Show for Loud {
    fn show(&self) -> String {
        self.0.to_uppercase()
    }
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

pub struct Wrap<T: ?Sized>(pub T);

pub struct DroppingWrap<T: ?Sized> {
    pub label: &'static str,
    pub value: T,
}

impl<T: ?Sized> Drop for DroppingWrap<T> {
    fn drop(&mut self) {
        println!("drop wrapper {}", self.label);
    }
}

pub struct Labelled<T: ?Sized> {
    pub label: String,
    pub count: u32,
    pub value: T,
}

/// A struct whose last field is a struct that holds the trait object in its own.
pub struct Outer<T: ?Sized> {
    pub tag: u8,
    pub inner: Wrap<T>,
}

/// Generic over a type a trait object of the standard library's stands for.
fn reported<E: Error + ?Sized>(error: &E) -> String {
    format!("failed: {error}")
}

fn polled<F: Future<Output = u8> + ?Sized>(future: Pin<&mut F>) -> Option<u8> {
    let mut context = Context::from_waker(Waker::noop());
    match future.poll(&mut context) {
        Poll::Ready(value) => Some(value),
        Poll::Pending => None,
    }
}

fn keep_future(_future: &dyn Future<Output = u8>) {}

struct Immediate(u8);

impl Future for Immediate {
    type Output = u8;

    fn poll(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<Self::Output> {
        Poll::Ready(self.get_mut().0)
    }
}

fn described(labelled: &Labelled<dyn Show>) -> String {
    format!(
        "{} x{}: {}",
        labelled.label,
        labelled.count,
        labelled.value.show()
    )
}

fn loud_value() -> Wrap<Loud> {
    Wrap(Loud("passed"))
}

fn shown_twice<T: Show + ?Sized>(first: &T, second: &T) -> String {
    format!("{} and {}", first.show(), second.show())
}

pub fn main() {
    let shown: Box<Wrap<dyn Show>> = Box::new(Wrap(1u8));
    println!("{}", shown.0.show());

    let loud: Box<Wrap<dyn Show>> = Box::new(Wrap(Loud("boxed")));
    println!("{}", loud.0.show());
    drop(loud);

    let dropping: Box<DroppingWrap<dyn Show>> = Box::new(DroppingWrap {
        label: "owned",
        value: Loud("wrapped"),
    });
    println!("{} {}", dropping.label, dropping.value.show());
    drop(dropping);

    let borrowed = Wrap(7u8);
    let viewed: &Wrap<dyn Show> = &borrowed;
    println!("{}", viewed.0.show());
    let passed = loud_value();
    println!("{}", shown_twice::<dyn Show>(&viewed.0, &passed.0));
    drop(passed);

    let mut labelled: Box<Labelled<dyn Show>> = Box::new(Labelled {
        label: String::from("first"),
        count: 1,
        value: Loud("labelled"),
    });
    labelled.count += 1;
    labelled.label.push('!');
    println!("{}", described(&labelled));

    let shared: Rc<Wrap<dyn Show>> = Rc::new(Wrap(Loud("shared")));
    let again = Rc::clone(&shared);
    println!("{} {}", shared.0.show(), Rc::strong_count(&again));
    drop(shared);
    println!("one left");
    drop(again);

    let shows: Vec<Box<Wrap<dyn Show>>> = vec![Box::new(Wrap(2u8)), Box::new(Wrap(Loud("listed")))];
    for each in &shows {
        println!("{}", each.0.show());
    }
    let mut outer: Box<Outer<dyn Show>> = Box::new(Outer {
        tag: 9,
        inner: Wrap(Loud("nested")),
    });
    outer.tag += 1;
    println!("{} {}", outer.tag, outer.inner.0.show());
    drop(outer);
    let failure: Box<dyn Error> = "broken".into();
    println!("{}", reported(failure.as_ref()));
    let mut pending: Pin<Box<dyn Future<Output = u8>>> = Box::pin(async { 4 });
    println!("{:?}", polled(pending.as_mut()));
    let mut immediate = Immediate(6);
    let borrowed: &mut dyn Future<Output = u8> = &mut immediate;
    println!("{:?}", polled(unsafe { Pin::new_unchecked(borrowed) }));
    keep_future(&Immediate(5));
    println!("shared future");
    println!("end");
}
