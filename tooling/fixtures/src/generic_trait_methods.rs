//! Methods of a trait generic over their own type parameters: required and default, bounded
//! and not, called on a type directly, through a bound of a generic function, and by a default
//! method, each handed the impl of its own bound that the call selects.

use std::fmt::Display;

trait Describe {
    fn name(&self) -> String;

    fn describe<T: Display>(&self, detail: T) -> String;

    fn pick<T>(&self, first: T, second: T) -> T;

    fn twice<T: Display + Copy>(&self, detail: T) -> String {
        format!("{} / {}", self.describe(detail), self.describe(detail))
    }
}

struct Cat {
    lives: u8,
}

struct Robot;

impl Describe for Cat {
    fn name(&self) -> String {
        String::from("cat")
    }

    fn describe<T: Display>(&self, detail: T) -> String {
        format!("{} with {} lives: {}", self.name(), self.lives, detail)
    }

    fn pick<T>(&self, first: T, second: T) -> T {
        if self.lives > 5 { first } else { second }
    }
}

impl Describe for Robot {
    fn name(&self) -> String {
        String::from("robot")
    }

    fn describe<T: Display>(&self, detail: T) -> String {
        format!("[{}] {}", self.name(), detail)
    }

    fn pick<T>(&self, _first: T, second: T) -> T {
        second
    }

    fn twice<T: Display + Copy>(&self, detail: T) -> String {
        format!("{detail}{detail}")
    }
}

fn show<D: Describe>(subject: &D, number: i64) -> String {
    format!("{} | {}", subject.describe(number), subject.twice('x'))
}

pub fn main() {
    let cat = Cat { lives: 9 };
    let robot = Robot;
    println!("{}", cat.describe("purrs"));
    println!("{}", robot.describe(42));
    println!("{}", cat.twice(1.5));
    println!("{}", robot.twice("ab"));
    println!("{}", show(&cat, -3));
    println!("{}", show(&robot, 7));
    println!("{} {}", cat.pick("first", "second"), robot.pick(1, 2));
    println!("{}", Cat { lives: 2 }.pick('a', 'b'));
}
