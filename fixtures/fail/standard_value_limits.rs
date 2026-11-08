// What the resolver has no form for among the standard library's values and the language's: a
// trait object held in a struct of the crate with a destructor.

pub trait Show {
    fn show(&self) -> u8;
}

impl Show for u8 {
    fn show(&self) -> u8 {
        *self
    }
}

pub struct Wrap<T: ?Sized>(pub T);

pub fn wrapped() -> u8 {
    let shown: Box<Wrap<dyn Show>> = Box::new(Wrap(1u8));
    //~^ ERROR rydshift: a trait object held in `Wrap<dyn Show>` is not supported
    shown.0.show()
}

impl<T: ?Sized> Drop for Wrap<T> {
    fn drop(&mut self) {}
}
