// A type's identity is no function of its parts': generic code that names a type it builds is
// handed it whole, by whoever knows it.

use std::any::TypeId;

pub fn grow<T: 'static>(depth: u32) -> TypeId {
    //~^ ERROR rydshift: the layouts this item hands on grow without end, as those of a function that calls itself at ever larger types do
    if depth == 0 {
        return TypeId::of::<T>();
    }
    grow::<(T, u32)>(depth - 1)
}

pub trait Named {
    fn named_with<U: 'static>(&self) -> TypeId;
}

impl<T: 'static> Named for Vec<T> {
    fn named_with<U: 'static>(&self) -> TypeId {
        //~^ ERROR rydshift: this method is handed whole the layout of `(T, U)`, built from its impl's type parameters and its own both, which neither its impl's record nor a call through its trait knows
        TypeId::of::<(T, U)>()
    }
}

pub fn named<N: Named>(named: &N) -> TypeId {
    named.named_with::<u8>()
}
