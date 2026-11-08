//! An inherent impl at a concrete argument, including an associated constant selected through
//! `Self`, is emitted as a constrained extension of the generic type.

struct Selected<T>(T);

struct ConstSelected<const VALUE: usize>;

impl Selected<u8> {
    const INCREMENT: u8 = 3;

    fn incremented(self) -> u8 {
        self.0.checked_add(Self::INCREMENT).unwrap_or(0)
    }
}

impl Selected<u16> {
    const INCREMENT: u16 = 4;

    fn incremented(self) -> u16 {
        self.0.checked_add(Self::INCREMENT).unwrap_or(0)
    }
}

impl ConstSelected<1> {
    const OUTPUT: usize = 10;

    fn output() -> usize {
        Self::OUTPUT
    }
}

impl ConstSelected<2> {
    const OUTPUT: usize = 20;

    fn output() -> usize {
        Self::OUTPUT
    }
}

pub fn main() {
    println!("{}", Selected(4_u8).incremented());
    println!("{}", Selected::<u8>::INCREMENT);
    let incremented: fn(Selected<u8>) -> u8 = Selected::<u8>::incremented;
    println!("{}", incremented(Selected(5)));
    println!("{}", Selected(6_u16).incremented());
    println!("{}", ConstSelected::<1>::output());
    println!("{}", ConstSelected::<1>::OUTPUT);
    println!("{}", ConstSelected::<2>::output());
    println!("{}", ConstSelected::<2>::OUTPUT);
}
