//! A value of an associated type generic over a parameter of its own, reached through a type
//! parameter: handed to generic code and given back, its layout read there, and the layout of
//! one an impl's method builds of its own parameter.

pub trait Combined {
    type Output<U>;

    fn combined<U>(&self) -> usize;
}

pub struct Holder<T>(pub T);

impl<T> Combined for Holder<T> {
    type Output<U> = (T, U);

    fn combined<U>(&self) -> usize {
        std::mem::size_of::<Self::Output<U>>()
    }
}

fn layout_through_a_parameter<C: Combined>() -> usize {
    std::mem::size_of::<C::Output<u8>>()
}

fn value_through_a_parameter<C: Combined>(value: C::Output<u8>) -> C::Output<u8> {
    value
}

pub fn main() {
    let given = value_through_a_parameter::<Holder<String>>((String::from("held"), 3));
    println!(
        "{given:?} {} {} {}",
        layout_through_a_parameter::<Holder<u32>>(),
        Holder(1_u16).combined::<u64>(),
        Holder(1_u8).0
    );
}
