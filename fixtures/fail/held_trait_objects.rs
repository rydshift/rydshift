// A trait object as a type parameter that a generic function holds in a struct of the crate:
// generic code reads the struct's fields as its own, and the struct is the pair of itself and
// the vtable.

pub trait Show {
    fn show(&self) -> u8;
}

impl Show for u8 {
    fn show(&self) -> u8 {
        *self
    }
}

pub struct Wrap<T: ?Sized>(pub T);

fn inside<T: Show + ?Sized>(wrapped: &Wrap<T>) -> u8 {
    wrapped.0.show()
}

pub fn called() -> u8 {
    let held = Wrap(1u8);
    let viewed: &Wrap<dyn Show> = &held;
    inside(viewed)
    //~^ ERROR rydshift: a trait object as `T` of `inside`, which holds it in a struct, is not supported
}
