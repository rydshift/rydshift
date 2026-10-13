//! A bound reached through a supertrait that is not the first one, and through two steps.

use std::fmt::Debug;

trait Named {
    fn name(&self) -> String;
}

trait Measured {
    fn size(&self) -> i32;
}

trait Tagged: Named {
    fn tag(&self) -> String {
        format!("#{}", self.name())
    }
}

trait Shape: Named + Measured + Copy + Debug {
    fn describe(&self) -> String {
        format!("{} of {}", self.name(), self.size())
    }
}

trait Solid: Shape + Tagged {
    fn volume(&self) -> i32;
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Cube(i32);

impl Named for Cube {
    fn name(&self) -> String {
        String::from("cube")
    }
}

impl Measured for Cube {
    fn size(&self) -> i32 {
        self.0
    }
}

impl Tagged for Cube {}

impl Shape for Cube {}

impl Solid for Cube {
    fn volume(&self) -> i32 {
        self.0 * self.0 * self.0
    }
}

fn second_supertrait<T: Shape>(shape: &T) -> i32 {
    shape.size()
}

fn first_supertrait<T: Shape>(shape: &T) -> String {
    shape.name()
}

fn duplicate<T: Clone>(value: &T) -> T {
    value.clone()
}

fn copied_through<T: Shape>(shape: &T) -> (T, T) {
    let kept = *shape;
    (kept, duplicate(shape))
}

fn two_steps<T: Solid>(solid: &T) -> String {
    format!(
        "{} {} {} {} {:?}",
        solid.name(),
        solid.size(),
        solid.tag(),
        solid.volume(),
        *solid
    )
}

pub fn main() {
    let cube = Cube(3);
    println!("{} {}", first_supertrait(&cube), second_supertrait(&cube));
    println!("{:?}", copied_through(&cube));
    println!("{}", two_steps(&cube));
    println!("{}", cube.describe());
}
