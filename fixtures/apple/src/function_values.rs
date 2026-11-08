//! Generic function values whose bounds are protocols Swift represents directly.

#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "Swift.Sendable"))]
trait Sendable {}

struct Number(u8);

impl Sendable for Number {}

fn identity<T: Sendable>(value: T) -> T {
    value
}

fn apply(function: fn(Number) -> Number, value: Number) -> Number {
    function(value)
}

pub fn main() {
    println!("{}", apply(identity::<Number>, Number(7)).0);
}
