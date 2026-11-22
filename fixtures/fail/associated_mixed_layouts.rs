// The impl that proves a bound of an associated type generic over a parameter of its own needs
// the layout of a projection of a parameter of the impl's, which no trait argument names, at that
// own parameter: the impl's record knows the one and a use of the bound the other, and neither
// knows the type whole.

pub trait Shaped {
    type Out<Item>;
}

pub struct Same;

impl Shaped for Same {
    type Out<Item> = Item;
}

pub trait Measured {
    fn size(&self) -> usize;
}

pub struct Held<V>(pub std::marker::PhantomData<V>);

impl<V> Measured for Held<V> {
    fn size(&self) -> usize {
        std::mem::size_of::<V>()
    }
}

pub trait Holder {
    type Holding<V>: Measured;
    //~^ ERROR rydshift: the impl that proves this bound of an associated type generic over parameters of its own needs the layout of `<Shape as Shaped>::Out<V>`, built of those parameters and of the impl's own, which neither the impl's record nor a use of the bound knows whole

    fn hold<V>(&self) -> Self::Holding<V>;
}

pub struct Shaping<Shape>(pub std::marker::PhantomData<Shape>);

impl<Shape: Shaped> Holder for Shaping<Shape> {
    type Holding<V> = Held<<Shape as Shaped>::Out<V>>;

    fn hold<V>(&self) -> Held<<Shape as Shaped>::Out<V>> {
        Held(std::marker::PhantomData)
    }
}

pub fn measured<H: Holder>(holder: &H) -> usize {
    holder.hold::<u16>().size()
}

pub fn main() {
    let _ = measured(&Shaping::<Same>(std::marker::PhantomData));
}
