//! Trait objects of the crate's traits whose supertraits of the standard library's, `AsRef`,
//! `PartialEq` and `Display`, name a closure generic code takes as a function: generic code
//! reaches the closure through the supertrait's object, crossed as the object is, objects of
//! those standard traits handed on their own cross the same way, and code that holds the closure
//! as itself reaches it through the object's views, an upcast and generic code bound by the view.

use std::fmt::{self, Display};

fn offset(base: i32, by: i32) -> impl Fn() -> i32 + Clone + 'static {
    move || base + by
}

trait Viewing<F: Fn() -> i32>: AsRef<F> + PartialEq<F> + Display {
    fn label(&self) -> i32;
}

struct Holder<F>(F, i32);

impl<F> AsRef<F> for Holder<F> {
    fn as_ref(&self) -> &F {
        &self.0
    }
}

impl<F: Fn() -> i32> PartialEq<F> for Holder<F> {
    fn eq(&self, other: &F) -> bool {
        other() == (self.0)()
    }
}

impl<F> Display for Holder<F> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "holder {}", self.1)
    }
}

impl<F: Fn() -> i32> Viewing<F> for Holder<F> {
    fn label(&self) -> i32 {
        self.1
    }
}

fn viewed<F: Fn() -> i32>(object: &dyn Viewing<F>, other: &F) -> String {
    let held = object.as_ref();
    format!("{object} {} {} {}", held(), object == other, object.label())
}

fn boxed_viewed<F: Fn() -> i32>(object: Box<dyn Viewing<F>>, other: F) -> bool {
    *object == other
}

fn standard<F: Fn() -> i32>(
    view: &dyn AsRef<F>,
    compared: &dyn PartialEq<F>,
    other: &F,
) -> (i32, bool) {
    ((view.as_ref())(), compared == other)
}

fn through<U, T: AsRef<U> + ?Sized>(value: &T) -> &U {
    value.as_ref()
}

pub fn main() {
    let base = 7;
    let holder = Holder(offset(base, 1), 3);
    println!("{}", viewed(&holder, &offset(base, 1)));
    println!("{}", viewed(&holder, &offset(base, 2)));
    println!(
        "{}",
        boxed_viewed(Box::new(Holder(offset(base, 4), 5)), offset(base, 4))
    );
    println!("{:?}", standard(&holder, &holder, &offset(base, 2)));
    let object: &dyn Viewing<_> = &holder;
    let view: &dyn AsRef<_> = object;
    println!(
        "{} {} {} {}",
        (object.as_ref())(),
        object == &offset(base, 2),
        (view.as_ref())(),
        (through(object))()
    );
}
