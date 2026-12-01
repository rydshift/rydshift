//! Covers: fixtures::supertrait_arguments.
//!
//! A trait of the crate's as a supertrait at several arguments, of generic code and of objects:
//! the methods of each, upcasts to each, and the drop of the value an object was made of.

use std::fmt::Debug;
use std::rc::Rc;

trait Conv<Made: Debug> {
    fn conv(&self) -> Made;

    fn twice(&self) -> (Made, Made) {
        (self.conv(), self.conv())
    }
}

trait Left: Conv<u8> {}

trait Right: Conv<String> {}

trait Top: Left + Right {
    fn all(&self) -> String {
        let left: u8 = self.conv();
        let right: String = self.conv();
        format!("{left}{right}")
    }
}

trait Pair<First: Debug, Second: Debug>: Conv<First> + Conv<Second> {}

struct Value(u8);

impl Conv<u8> for Value {
    fn conv(&self) -> u8 {
        self.0
    }
}

impl Conv<String> for Value {
    fn conv(&self) -> String {
        format!("w{}", self.0)
    }
}

impl Left for Value {}

impl Right for Value {}

impl Top for Value {}

impl Pair<u8, String> for Value {}

impl Pair<u8, u8> for Value {}

impl Drop for Value {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn conv<Made: Debug, Given: Conv<Made> + ?Sized>(given: &Given) -> (Made, Made) {
    given.twice()
}

fn pair<First: Debug, Second: Debug>(given: &dyn Pair<First, Second>) {
    println!(
        "{:?} {:?}",
        conv::<First, _>(given),
        conv::<Second, _>(given)
    );
}

fn top<Given: Top + ?Sized>(given: &Given) {
    println!("{} {:?}", given.all(), conv::<String, _>(given));
}

pub fn main() {
    let value = Value(3);
    top(&value);
    pair::<u8, String>(&value);
    pair::<u8, u8>(&value);
    let boxed: Box<dyn Top> = Box::new(Value(9));
    top(&*boxed);
    let right: Box<dyn Right> = boxed;
    println!("{}", right.conv());
    let shared: Rc<dyn Pair<u8, String>> = Rc::new(Value(5));
    let upcast: Rc<dyn Conv<String>> = shared.clone();
    println!("{:?} {}", upcast.twice(), Rc::strong_count(&shared));
}
