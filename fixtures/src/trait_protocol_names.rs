//! Trait type and associated type names that coincide with the generated protocol's `Value`.

trait Generic<Value> {
    fn next(value: Value) -> Value;
}

impl Generic<u8> for () {
    fn next(value: u8) -> u8 {
        value + 1
    }
}

trait Associated {
    type Value;

    fn value() -> Self::Value;
}

impl Associated for () {
    type Value = u8;

    fn value() -> Self::Value {
        2
    }
}

pub fn main() {
    println!(
        "{} {}",
        <() as Generic<u8>>::next(1),
        <() as Associated>::value()
    );
}
