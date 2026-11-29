//! A derived `Debug` of fieldless enums: of two variants, and of many, which the derive writes
//! through the formatter's table of the variants' names.

#[derive(Debug, Clone, Copy)]
enum Pair {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy)]
enum Weekday {
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

#[derive(Debug, Clone, Copy)]
enum Named {
    Ä,
    Ünïcode,
    Ascii,
}

pub fn main() {
    println!("{:?} {:?}", Pair::Left, Pair::Right);
    for day in [
        Weekday::Sunday,
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
    ] {
        println!("{day:?} [{day:>12?}] [{day:<12?}]");
    }
    println!("{:?} {:?} {:?}", Named::Ä, Named::Ünïcode, Named::Ascii);
    println!("{:#?}", (Weekday::Friday, Pair::Left));
}
