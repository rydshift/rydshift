//! Generic items that leave nothing of their own in the output: trait aliases, which expand
//! where they are named, generic constants, type aliases with const parameters, and traits
//! with const parameters.

use std::fmt::{Debug, Display};

pub trait Shown = Display;
pub trait Listed = Debug + Clone;
pub trait Bytes = Iterator<Item = u8>;
pub trait Comparable<T> = PartialEq<T> + PartialOrd<T>;
pub trait Labelled = Shown + Named;

pub trait Named {
    fn name(&self) -> String;
}

#[derive(Debug, Clone, PartialEq)]
struct Crab {
    legs: u8,
}

impl Display for Crab {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "crab with {} legs", self.legs)
    }
}

impl Named for Crab {
    fn name(&self) -> String {
        String::from("Ferris")
    }
}

fn shown<T: Shown>(value: T) -> String {
    format!("<{value}>")
}

fn twice<T>(value: &T) -> String
where
    T: Listed,
{
    let copy = value.clone();
    format!("{value:?} {copy:?}")
}

fn total(bytes: impl Bytes) -> u32 {
    bytes.map(u32::from).sum()
}

fn between<T: Comparable<T>>(value: &T, low: &T, high: &T) -> bool {
    value >= low && value < high && value != low
}

fn labelled<T: Labelled>(value: &T) -> String {
    format!("{}: {value}", value.name())
}

fn described(value: &dyn Shown) -> String {
    format!("[{value}]")
}

struct Wrapper<T: Listed> {
    inner: T,
}

impl<T: Listed> Wrapper<T> {
    fn copied(&self) -> (T, String) {
        (self.inner.clone(), format!("{:?}", self.inner))
    }
}

pub const NOTHING<T>: Option<T> = None;
pub const DOUBLE_WIDTH<T: Width>: u32 = T::BITS * 2;

pub trait Width {
    const BITS: u32;
}

impl Width for u8 {
    const BITS: u32 = 8;
}

impl Width for (u8, u32) {
    const BITS: u32 = 40;
}

fn widest<T: Width, U: Width>() -> u32 {
    DOUBLE_WIDTH::<T>.max(DOUBLE_WIDTH::<U>)
}
pub const EMPTY<T>: Vec<T> = Vec::new();
pub const FILLED<const N: usize>: [u8; N] = [7; N];
pub const PAIRED<T: Copy, const N: usize>: (Option<T>, usize) = (None, N * 2);

fn filled_sum<const N: usize>() -> u32 {
    FILLED::<N>.iter().map(|byte| u32::from(*byte)).sum()
}

pub type Block<const N: usize> = [u8; N];
pub type Grid<T, const W: usize, const H: usize> = [[T; W]; H];

fn block_total<const N: usize>(block: Block<N>) -> u32 {
    block.iter().map(|byte| u32::from(*byte)).sum()
}

fn grid_corners(grid: &Grid<char, 3, 2>) -> String {
    format!("{}{}", grid[0][0], grid[1][2])
}

struct Packet {
    header: Block<2>,
    body: Block<4>,
}

pub trait Sized2<const N: usize> {
    fn size(&self) -> usize {
        N
    }

    fn doubled(&self) -> usize {
        self.size() * 2
    }
}

pub trait Scaled<const FACTOR: u32>: Debug {
    fn scale(&self, value: u32) -> u32 {
        value * FACTOR
    }
}

#[derive(Debug)]
struct Small;

#[derive(Debug)]
struct Large(u8);

impl Sized2<4> for Small {}
impl Sized2<16> for Large {
    fn size(&self) -> usize {
        16 + usize::from(self.0)
    }
}
impl Sized2<1> for Large {}
impl Scaled<3> for Small {}
impl<const F: u32> Scaled<F> for Large {}

fn sized_four<T: Sized2<4>>(value: &T) -> usize {
    value.doubled()
}

fn scaled_by<const F: u32, T: Scaled<F>>(value: &T, by: u32) -> String {
    format!("{value:?} {}", value.scale(by))
}

fn object_size(value: &dyn Sized2<16>) -> usize {
    value.size()
}

pub fn main() {
    let crab = Crab { legs: 8 };
    println!("{} {}", shown(5), shown(&crab));
    println!("{}", twice(&vec![1, 2]));
    println!("{}", total(vec![1u8, 2, 250].into_iter()));
    println!(
        "{} {} {}",
        between(&5, &1, &9),
        between(&1, &1, &9),
        between(&"m", &"a", &"z")
    );
    println!("{}", labelled(&crab));
    println!("{} {}", described(&3.5), described(&crab));
    let wrapper = Wrapper { inner: crab };
    let (copy, text) = wrapper.copied();
    println!("{copy} {text}");

    let nothing: Option<String> = NOTHING;
    let mut first = EMPTY::<u8>;
    let second = EMPTY::<u8>;
    first.push(1);
    println!("{nothing:?} {:?} {first:?} {second:?}", NOTHING::<u8>);
    println!(
        "{} {} {}",
        DOUBLE_WIDTH::<u8>,
        DOUBLE_WIDTH::<(u8, u32)>,
        widest::<u8, (u8, u32)>()
    );
    println!("{:?} {}", FILLED::<3>, filled_sum::<5>());
    println!("{:?} {:?}", PAIRED::<char, 4>, PAIRED::<bool, 0>);

    let packet = Packet {
        header: [1, 2],
        body: [3, 4, 5, 6],
    };
    println!(
        "{} {} {}",
        block_total(packet.header),
        block_total(packet.body),
        block_total::<0>([])
    );
    println!("{}", grid_corners(&[['a', 'b', 'c'], ['d', 'e', 'f']]));

    let large = Large(2);
    println!(
        "{} {} {} {}",
        Small.size(),
        sized_four(&Small),
        Sized2::<16>::size(&large),
        Sized2::<1>::doubled(&large)
    );
    println!(
        "{} {} {}",
        Small.scale(5),
        scaled_by::<7, _>(&large, 2),
        scaled_by::<3, _>(&Small, 1)
    );
    println!("{}", object_size(&large));
}
