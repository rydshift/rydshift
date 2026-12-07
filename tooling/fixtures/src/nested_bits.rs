//! A number written as its bits nested forty deep, as typenum writes one: the proof of each level
//! holds the proof of the level below through the impl's bound and again through its supertrait's
//! impl, so the proofs share what they hold. Read through a bound where the number is concrete and
//! where generic code builds a level above its parameter.

trait Sealed {}

trait Bit: Sealed + Copy {
    const BIT: u8;
}

trait Unsigned: Sealed + Copy {
    const USIZE: usize;

    fn to_usize() -> usize {
        Self::USIZE
    }

    fn bits() -> u32;
}

#[derive(Clone, Copy)]
struct B0;

#[derive(Clone, Copy)]
struct B1;

#[derive(Clone, Copy)]
struct UTerm;

#[derive(Clone, Copy)]
struct UInt<U, B>(U, B);

impl Sealed for B0 {}
impl Sealed for B1 {}

impl Bit for B0 {
    const BIT: u8 = 0;
}

impl Bit for B1 {
    const BIT: u8 = 1;
}

impl Sealed for UTerm {}

impl Unsigned for UTerm {
    const USIZE: usize = 0;

    fn bits() -> u32 {
        0
    }
}

impl<U: Unsigned, B: Bit> Sealed for UInt<U, B> {}

impl<U: Unsigned, B: Bit> Unsigned for UInt<U, B> {
    const USIZE: usize = B::BIT as usize | U::USIZE << 1;

    fn bits() -> u32 {
        U::bits() + 1
    }
}

type N1 = UInt<UTerm, B1>;
type N2 = UInt<N1, B0>;
type N3 = UInt<N2, B1>;
type N4 = UInt<N3, B0>;
type N5 = UInt<N4, B1>;
type N6 = UInt<N5, B0>;
type N7 = UInt<N6, B1>;
type N8 = UInt<N7, B0>;
type N9 = UInt<N8, B1>;
type N10 = UInt<N9, B0>;
type N11 = UInt<N10, B1>;
type N12 = UInt<N11, B0>;
type N13 = UInt<N12, B1>;
type N14 = UInt<N13, B0>;
type N15 = UInt<N14, B1>;
type N16 = UInt<N15, B0>;
type N17 = UInt<N16, B1>;
type N18 = UInt<N17, B0>;
type N19 = UInt<N18, B1>;
type N20 = UInt<N19, B0>;
type N21 = UInt<N20, B1>;
type N22 = UInt<N21, B0>;
type N23 = UInt<N22, B1>;
type N24 = UInt<N23, B0>;
type N25 = UInt<N24, B1>;
type N26 = UInt<N25, B0>;
type N27 = UInt<N26, B1>;
type N28 = UInt<N27, B0>;
type N29 = UInt<N28, B1>;
type N30 = UInt<N29, B0>;
type N31 = UInt<N30, B1>;
type N32 = UInt<N31, B0>;
type N33 = UInt<N32, B1>;
type N34 = UInt<N33, B0>;
type N35 = UInt<N34, B1>;
type N36 = UInt<N35, B0>;
type N37 = UInt<N36, B1>;
type N38 = UInt<N37, B0>;
type N39 = UInt<N38, B1>;
type N40 = UInt<N39, B0>;

fn size<N: Unsigned>() -> usize {
    N::to_usize()
}

/// The number one bit wider than `N`, built in generic code.
fn doubled<N: Unsigned>() -> (usize, u32) {
    (size::<UInt<N, B0>>(), <UInt<N, B1>>::bits())
}

pub fn main() {
    println!("{} in {} bits", size::<N40>(), N40::bits());
    println!("{} in {} bits", size::<N20>(), N20::bits());
    let (wider, bits) = doubled::<N39>();
    println!("{wider} in {bits} bits");
    println!("{}", size::<N40>() == size::<N40>());
}
