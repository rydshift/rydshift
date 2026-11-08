//! A trait impl method queries the layout of a projection built from both the impl's type
//! parameter and the method's own. The record retains the impl specialization while a call
//! through the trait hands the method argument.

pub trait CombinedLayout {
    type Output<U>;

    fn combined_layout<U>(&self) -> usize;
}

pub struct Holder<T>(pub T);

impl<T> CombinedLayout for Holder<T> {
    type Output<U> = (T, U);

    fn combined_layout<U>(&self) -> usize {
        std::mem::size_of::<Self::Output<U>>()
    }
}

pub fn main() {
    println!("combined layout {}", Holder(3_u32).combined_layout::<u64>());
}
