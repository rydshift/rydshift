//! `MaybeUninit::new` and `Box::new_uninit` initialize storage without reading it first.

use std::mem::MaybeUninit;

pub fn main() {
    let _local = MaybeUninit::new(5_u32);
    println!("local initialized");

    let boxed = Box::<String>::new_uninit();
    let boxed = Box::write(boxed, String::from("boxed"));
    println!("{boxed}");
}
