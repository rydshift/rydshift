//! A direct call of a trait impl method is handed the layouts needed by another method of the
//! same impl's witness, even when the selected method does not read them itself.

use std::marker::PhantomData;

trait Values<T> {
    fn sorted(values: Vec<T>) -> Vec<T>;
    fn label() -> &'static str;
}

struct Sorter<T>(PhantomData<T>);

impl<T: Ord> Values<T> for Sorter<T> {
    fn sorted(mut values: Vec<T>) -> Vec<T> {
        values.sort();
        values
    }

    fn label() -> &'static str {
        "sorted"
    }
}

fn label<T: Ord>() -> &'static str {
    Sorter::<T>::label()
}

pub fn main() {
    println!("{}", label::<u8>());
    println!("{:?}", Sorter::<u8>::sorted(vec![3_u8, 1_u8, 2_u8]));
}
