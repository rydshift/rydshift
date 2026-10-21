//! `PhantomData` formatted where the type it marks is a type parameter: generic code is handed
//! the type's name, as it is handed its layout.

use std::marker::PhantomData;

fn marked<T>(marker: PhantomData<T>) -> String {
    format!("{marker:?}")
}

#[derive(Debug)]
struct Tagged<T> {
    value: u8,
    marker: PhantomData<T>,
}

fn tagged<T>(value: u8) -> Tagged<T> {
    Tagged {
        value,
        marker: PhantomData,
    }
}

fn nested<T>() -> String {
    marked::<Vec<T>>(PhantomData)
}

pub fn main() {
    println!("{}", marked::<u8>(PhantomData));
    println!("{}", marked::<String>(PhantomData));
    println!("{}", marked::<Option<(u8, &str)>>(PhantomData));
    let three = tagged::<i64>(3);
    println!("{three:?} {}", three.value);
    println!(
        "{:?}",
        Tagged::<char> {
            value: 1,
            marker: PhantomData,
        }
    );
    println!("{}", nested::<u16>());
}
