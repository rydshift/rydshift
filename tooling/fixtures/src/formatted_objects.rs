//! A trait object of a trait whose supertraits are `Debug` and `Display`, handed to generic code
//! that takes the trait, and to code that takes one of its supertraits; a method taking its
//! receiver in an `Rc` and in a pin; and an impl of another trait for the object.

use std::fmt::{self, Debug, Display};
use std::pin::Pin;
use std::rc::Rc;

trait Named: Debug + Display {
    fn name(&self) -> String;
    fn shared_name(self: Rc<Self>) -> String;
    fn pinned(self: Pin<&mut Self>) -> usize;
}

#[derive(Debug)]
struct Tag(String);

impl Display for Tag {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "#{}", self.0)
    }
}

impl Named for Tag {
    fn name(&self) -> String {
        self.0.clone()
    }

    fn shared_name(self: Rc<Self>) -> String {
        format!("{}x{}", self.0, Rc::strong_count(&self))
    }

    fn pinned(self: Pin<&mut Self>) -> usize {
        self.0.len()
    }
}

trait Describe {
    fn describe(&self) -> String;
}

impl Describe for dyn Named {
    fn describe(&self) -> String {
        format!("named {self}")
    }
}

fn generic_name<T: Named + ?Sized>(value: &T) -> String {
    format!("{} {value:?} {value}", value.name())
}

fn shown<T: Display + ?Sized>(value: &T) -> String {
    value.to_string()
}

#[expect(
    clippy::unnecessary_box_pin,
    reason = "the fixture holds a trait object pinned in a box"
)]
pub fn main() {
    let shared: Rc<dyn Named> = Rc::new(Tag(String::from("c")));
    let boxed: Box<dyn Named> = Box::new(Tag(String::from("b")));
    let mut pinned = Box::pin(Tag(String::from("ppp")));
    let pinned_dyn: Pin<&mut dyn Named> = pinned.as_mut();
    println!(
        "{} {} {}",
        generic_name(&*shared),
        shown(&*boxed),
        boxed.describe()
    );
    println!(
        "{} {}",
        pinned_dyn.pinned(),
        Rc::clone(&shared).shared_name()
    );
}
