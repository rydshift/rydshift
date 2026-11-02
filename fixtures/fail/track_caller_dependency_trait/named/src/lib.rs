// A trait no impl of which in this crate tracks its caller, called through a bound.

pub trait Named {
    fn name(&self) -> u8;
}

pub fn name_of<T: Named>(value: &T) -> u8 {
    value.name()
}
