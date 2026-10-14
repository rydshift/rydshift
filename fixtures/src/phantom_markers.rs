//! A `PhantomData` formats as its own name and the name of the type it marks, as rustc names it,
//! whatever the formatter's options; copying one copies nothing.

use std::marker::PhantomData;

#[derive(Debug, Clone, Copy)]
struct Marker;

#[derive(Debug, Clone, Copy)]
struct Tagged {
    id: u8,
    marker: PhantomData<Marker>,
}

pub fn main() {
    println!("{:?}", PhantomData::<u8>);
    println!("{:?}", PhantomData::<String>);
    println!("{:?}", PhantomData::<Vec<Option<i32>>>);
    println!("{:?}", PhantomData::<&str>);
    println!("{:?}", PhantomData::<(u8, char)>);
    println!("{:?}", PhantomData::<[u16; 3]>);
    println!("{:?}", PhantomData::<Marker>);
    let tagged = Tagged {
        id: 7,
        marker: PhantomData,
    };
    let copied = tagged;
    println!("{tagged:?} {}", copied.id);
    println!("{tagged:#?}");
    println!("[{:>40?}]", PhantomData::<Marker>);
    println!("{:?}", Some(copied.marker));
}
