//! A trait's default associated type, taken by an impl that does not repeat it and used through
//! a projection of the impl.

trait Make {
    type Item: Clone = String;
}

struct Made;

impl Make for Made {}

fn identity(value: <Made as Make>::Item) -> <Made as Make>::Item {
    value.clone()
}

pub fn main() {
    println!("{}", identity(String::from("default")));
}
