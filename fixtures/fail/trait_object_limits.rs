// What a trait object cannot be: a standard trait's that the runtime has no vtable for, one with
// no trait of its own, one of a trait with an associated type or a generic method, and one held
// inside a struct of the crate.

pub trait Show {
    fn show(&self) -> u8;
}

impl Show for u8 {
    fn show(&self) -> u8 {
        *self
    }
}

pub trait Source {
    type Item;
    fn get(&self) -> Self::Item;
}

pub struct One;

impl Source for One {
    type Item = u8;
    fn get(&self) -> u8 {
        1
    }
}

pub trait Shape {
    fn area(&self) -> u32;
    fn scaled<T: Into<u32>>(&self, by: T) -> u32
    where
        Self: Sized,
    {
        self.area() * by.into()
    }
}

pub struct Square(pub u32);

impl Shape for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

pub fn iterate() -> Option<u8> {
    let mut items: Box<dyn Iterator<Item = u8>> = Box::new(vec![1u8].into_iter());
    //~^ ERROR rydshift: standard trait object `dyn Iterator` is not supported
    items.next()
}

pub fn associated() -> u8 {
    let source: &dyn Source<Item = u8> = &One;
    //~^ ERROR rydshift: an associated type on a trait object is not supported
    source.get()
}

pub fn generic_method() -> u32 {
    let shape: &dyn Shape = &Square(2);
    //~^ ERROR rydshift: a generic method on a trait object is not supported
    shape.area()
}
