//! A trait object's vtable omits an associated type that requires `Self: Sized`.

trait Visible {
    type Hidden
    where
        Self: Sized;

    fn value(&self) -> u8;
}

struct Number(u8);

impl Visible for Number {
    type Hidden = String;

    fn value(&self) -> u8 {
        self.0
    }
}

fn read(value: &dyn Visible) -> u8 {
    value.value()
}

pub fn main() {
    println!("{}", read(&Number(7)));
}
