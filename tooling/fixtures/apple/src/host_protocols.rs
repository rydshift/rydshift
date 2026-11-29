pub trait Parent {
    fn number(&self) -> u32;
}

#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "Foundation.URLSessionDelegate")
)]
pub trait GenericAdapter<T>: Parent {}

pub struct Value(pub u32);

impl Parent for Value {
    fn number(&self) -> u32 {
        self.0
    }
}

impl GenericAdapter<u8> for Value {}

pub fn number<T: GenericAdapter<u8>>(value: &T) -> u32 {
    value.number()
}

pub fn main() {
    println!("{}", number(&Value(7)));
}
