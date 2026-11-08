//! A box lends its contents through `AsMut`, directly and through a generic witness.

fn increment<T: AsMut<u32>>(mut value: T) -> T {
    *value.as_mut() += 1;
    value
}

pub fn main() {
    let mut boxed = Box::new(4_u32);
    *boxed.as_mut() += 2;
    println!("{}", *boxed);
    let boxed = increment(Box::new(8_u32));
    println!("{}", *boxed);
}
