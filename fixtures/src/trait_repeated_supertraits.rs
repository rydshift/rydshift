//! Repeated routes to a supertrait select the same impl, as Rust coherence requires.

trait Parent {
    fn value(&self) -> u8;
}

#[expect(
    clippy::trait_duplication_in_bounds,
    reason = "the repeated bound is the behavior under test"
)]
trait Direct: Parent + Parent {}

#[expect(
    clippy::trait_duplication_in_bounds,
    reason = "the repeated bound is the behavior under test"
)]
trait Where
where
    Self: Parent + Parent,
{
}

trait Split: Parent
where
    Self: Parent,
{
}

struct Value;

impl Parent for Value {
    fn value(&self) -> u8 {
        7
    }
}

impl Direct for Value {}
impl Where for Value {}
impl Split for Value {}

fn through_parent<Value: Parent>(value: &Value) -> u8 {
    value.value()
}

fn direct<Value: Direct>(value: &Value) -> u8 {
    through_parent(value)
}

fn where_bound<Value: Where>(value: &Value) -> u8 {
    through_parent(value)
}

fn split<Value: Split>(value: &Value) -> u8 {
    through_parent(value)
}

pub fn main() {
    println!("{}", direct(&Value));
    println!("{}", where_bound(&Value));
    println!("{}", split(&Value));
}
