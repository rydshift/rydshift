// The impl that proves a bound of an associated type generic over a parameter of its own needs
// the layout of that parameter: generic code that reads the bound's record knows it, and the
// record is handed none of it.

pub trait Measured {
    fn size(&self) -> usize;
}

pub struct Held<V>(pub V);

impl<V> Measured for Held<V> {
    fn size(&self) -> usize {
        std::mem::size_of::<V>()
    }
}

pub trait Holder {
    type Holding<V>: Measured;
    //~^ ERROR rydshift: the impl that proves this bound of an associated type generic over parameters of its own needs the layout of `V`, built of them, which nothing hands the bound's record

    fn hold<V>(&self, value: V) -> Self::Holding<V>;
}

pub struct Boxes;

impl Holder for Boxes {
    type Holding<V> = Held<V>;

    fn hold<V>(&self, value: V) -> Held<V> {
        Held(value)
    }
}

pub fn measured<H: Holder>(holder: &H) -> usize {
    holder.hold(7_u16).size()
}

pub fn main() {
    let _ = measured(&Boxes);
}
