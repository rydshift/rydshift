//! Covers: fixtures::supertrait_paths, fixtures::binder_bounds, fixtures::extension_traits,
//! fixtures::trait_own_consts.
//! Bounds as rustc reads them: through a supertrait that is not the first, through two steps,
//! through an inherited associated type's bound; through a binder over every lifetime at a const
//! parameter and over tuples; a generic associated type bounded by `Iterator`; traits that extend
//! iterators as `itertools` does (defaults over `Self: Iterator`, a blanket impl, an impl generic
//! over an iterator it does not fix); methods with const parameters of their own, scalar and
//! structural, handed on through bounds and taken as values; and an object of an impl bound by
//! `ExactSizeIterator`, which reaches its items through `Iterator`.

use std::fmt::{Debug, Display};
use std::marker::ConstParamTy;

use crate::kit::Loud;

trait Named {
    fn name(&self) -> String;
}

trait Measured {
    fn size(&self) -> i32;
}

trait Tagged: Named {
    fn tag(&self) -> String {
        format!("#{}", self.name())
    }
}

trait Shape: Named + Measured + Copy + Debug {
    fn describe(&self) -> String {
        format!("{} of {}", self.name(), self.size())
    }
}

trait Solid: Shape + Tagged {
    fn volume(&self) -> i32;
}

trait Parts: Sized {
    type Part: Ord;
}

trait Detailed: Parts {}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Cube(i32);

impl Named for Cube {
    fn name(&self) -> String {
        String::from("cube")
    }
}

impl Measured for Cube {
    fn size(&self) -> i32 {
        self.0
    }
}

impl Tagged for Cube {}

impl Shape for Cube {}

impl Solid for Cube {
    fn volume(&self) -> i32 {
        self.0 * self.0 * self.0
    }
}

impl Parts for Cube {
    type Part = i32;
}

impl Detailed for Cube {}

fn duplicate<T: Clone>(value: &T) -> T {
    value.clone()
}

fn supertraits<T: Solid>(solid: &T) -> String {
    let kept = *solid;
    format!(
        "{} {} {} {} {:?} {:?}",
        solid.name(),
        solid.size(),
        solid.tag(),
        solid.volume(),
        kept,
        duplicate(solid)
    )
}

fn inherited_projection<T: Detailed>(part: T::Part) -> T::Part {
    part
}

fn inherited_order<Container: Parts>(left: Container::Part, right: Container::Part) -> bool {
    left < right
}

/// What a value is seen as for the lifetime `'a` of a borrow of it.
pub trait Shaped<'a> {
    type Output: Debug;

    fn shape(&'a self) -> Self::Output;

    fn described(&'a self) -> String;
}

fn with_shape<'a, Y: Shaped<'a>, F: FnOnce(&Y::Output) -> R, R>(value: &'a Y, make: F) -> R {
    make(&value.shape())
}

impl<'a> Shaped<'a> for u8 {
    type Output = u16;

    fn shape(&'a self) -> u16 {
        u16::from(*self) * 2
    }

    fn described(&'a self) -> String {
        format!("byte {self}")
    }
}

impl<'a, T: 'static + for<'b> Shaped<'b>, const N: usize> Shaped<'a> for [T; N] {
    type Output = (usize, Option<<T as Shaped<'a>>::Output>);

    fn shape(&'a self) -> Self::Output {
        (N, self.first().map(Shaped::shape))
    }

    fn described(&'a self) -> String {
        with_shape(self, |shape| format!("{N} of {shape:?}"))
    }
}

impl<'a, First: 'static + for<'b> Shaped<'b>, Second: 'static + for<'b> Shaped<'b>> Shaped<'a>
    for (First, Second)
{
    type Output = (
        <First as Shaped<'a>>::Output,
        <Second as Shaped<'a>>::Output,
    );

    fn shape(&'a self) -> Self::Output {
        (self.0.shape(), self.1.shape())
    }

    fn described(&'a self) -> String {
        with_shape(self, |shape| format!("pair of {shape:?}"))
    }
}

fn shown<T: 'static + for<'b> Shaped<'b>>(value: &T) -> String {
    format!("{:?}", value.shape())
}

pub trait Source {
    type Bytes<'s>: Iterator<Item = u8>
    where
        Self: 's;

    fn bytes(&self) -> Self::Bytes<'_>;
}

struct Held(Vec<u8>);

impl Source for Held {
    type Bytes<'s> = std::iter::Copied<std::slice::Iter<'s, u8>>;

    fn bytes(&self) -> Self::Bytes<'_> {
        self.0.iter().copied()
    }
}

fn first<S: Source>(source: &S) -> Option<u8> {
    source.bytes().next()
}

fn total<S: Source>(source: &S) -> u32 {
    source.bytes().map(u32::from).sum()
}

/// What an iterator gains, as `Itertools` does.
pub trait Extra: Iterator {
    fn largest_item(self) -> Option<Self::Item>
    where
        Self: Sized,
        Self::Item: PartialOrd,
    {
        let mut best: Option<Self::Item> = None;
        for item in self {
            best = match best {
                Some(current) if current > item => Some(current),
                _ => Some(item),
            };
        }
        best
    }

    fn item_at(mut self, index: usize) -> Option<Self::Item>
    where
        Self: Sized,
    {
        self.nth(index)
    }

    /// The sum of the items, as `itertools`'s `sum1`: the first is chained back onto the rest.
    fn sum1<S>(mut self) -> Option<S>
    where
        Self: Sized,
        S: std::iter::Sum<Self::Item>,
    {
        self.next()
            .map(|first| std::iter::once(first).chain(self).sum())
    }

    fn joined(self, separator: &str) -> String
    where
        Self: Sized,
        Self::Item: Display,
    {
        let mut text = String::new();
        for (index, item) in self.enumerate() {
            if index > 0 {
                text.push_str(separator);
            }
            text.push_str(&item.to_string());
        }
        text
    }
}

impl<I: Iterator> Extra for I {}

impl Display for Loud {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

/// An iterator of the crate's over names.
struct Names(Vec<&'static str>);

impl Iterator for Names {
    type Item = Loud;

    fn next(&mut self) -> Option<Loud> {
        if self.0.is_empty() {
            None
        } else {
            Some(Loud(self.0.remove(0)))
        }
    }
}

pub trait Picking<I> {
    fn pick(self, iterator: I) -> Option<String>;
}

impl<I: Iterator> Picking<I> for usize
where
    I::Item: Display,
{
    fn pick(self, mut iterator: I) -> Option<String> {
        iterator.nth(self).map(|item| item.to_string())
    }
}

fn louds(names: &[&'static str]) -> std::vec::IntoIter<Loud> {
    names
        .iter()
        .map(|name| Loud(name))
        .collect::<Vec<_>>()
        .into_iter()
}

trait Scaled {
    fn value(&self) -> u32;

    fn scaled<const N: u32>(&self) -> u32 {
        self.value() * N
    }

    fn padded<const N: usize>(&self) -> [u32; N];
}

struct Plain(u32);

#[derive(ConstParamTy, Eq, PartialEq)]
struct Increment {
    amount: u32,
}

struct Increased<const BY: Increment>(u32);

impl<const BY: Increment> Scaled for Increased<BY> {
    fn value(&self) -> u32 {
        self.0 + BY.amount
    }

    fn padded<const N: usize>(&self) -> [u32; N] {
        [self.value(); N]
    }
}

impl Scaled for Plain {
    fn value(&self) -> u32 {
        self.0
    }

    fn padded<const N: usize>(&self) -> [u32; N] {
        [self.0; N]
    }
}

struct Offset(u32);

impl Scaled for Offset {
    fn value(&self) -> u32 {
        self.0
    }

    fn scaled<const N: u32>(&self) -> u32 {
        self.0 * N + 1
    }

    fn padded<const N: usize>(&self) -> [u32; N] {
        std::array::from_fn(|index| self.0 + u32::try_from(index).unwrap_or(u32::MAX))
    }
}

fn through<S: Scaled>(scaled: &S) -> (u32, [u32; 2]) {
    (scaled.scaled::<3>(), scaled.padded::<2>())
}

fn handed_on<S: Scaled, const N: u32>(scaled: &S) -> u32 {
    scaled.scaled::<N>()
}

fn structural<const BY: Increment>(value: &Increased<BY>) -> u32 {
    value.scaled::<2>()
}

trait Stepped<const STEP: u32> {
    fn start(&self) -> u32;

    fn stepped<const TIMES: u32>(&self) -> u32 {
        self.start() + STEP * TIMES
    }
}

impl Stepped<5> for Plain {
    fn start(&self) -> u32 {
        self.0
    }
}

/// What measures an iterator it is handed.
trait Gauge<T> {
    fn gauge(&self, items: &T) -> usize;
}

struct Lengths;

// `ExactSizeIterator` reaches the items' type through `Iterator`, which the impl is bound by too.
impl<T: ExactSizeIterator> Gauge<T> for Lengths {
    fn gauge(&self, items: &T) -> usize {
        items.len()
    }
}

fn gauged() {
    let items = vec![String::from("a"), String::from("b")].into_iter();
    let gauge: Box<dyn Gauge<std::vec::IntoIter<String>>> = Box::new(Lengths);
    println!("gauged {}", gauge.gauge(&items));
}

pub fn main() {
    let cube = Cube(3);
    println!(
        "{} {} {}",
        supertraits(&cube),
        cube.describe(),
        inherited_projection::<Cube>(7)
    );
    println!("inherited order {}", inherited_order::<Cube>(3, 7));
    println!(
        "{:?} {:?} {:?}",
        7_u8.shape(),
        [3_u8, 4, 5].shape(),
        (1_u8, [2_u8, 6]).shape()
    );
    println!(
        "{} {} {} {}",
        shown(&[9_u8; 2]),
        shown(&(4_u8, 8_u8)),
        [3_u8, 1].described(),
        (5_u8, [7_u8]).described()
    );
    let held = Held(vec![1, 2, 3, 250]);
    println!(
        "{:?} {:?} {}",
        first(&held),
        held.bytes().rev().collect::<Vec<u8>>(),
        total(&held)
    );
    println!("{:?}", [3_u8, 9, 4].into_iter().largest_item());
    let largest = louds(&["b", "d", "a"]).largest_item();
    println!("largest {:?}", largest.as_ref().map(|item| item.0));
    drop(largest);
    let at = louds(&["x", "y", "z"]).item_at(1);
    println!("at {:?}", at.as_ref().map(|item| item.0));
    drop(at);
    println!(
        "{} {:?} {:?}",
        louds(&["p", "q"]).joined(", "),
        [3_u32, 9, 4].into_iter().sum1::<u32>(),
        std::iter::empty::<u32>().sum1::<u32>()
    );
    println!(
        "{:?}",
        Names(vec!["s", "t"])
            .map(|item| item.0.len())
            .sum1::<usize>()
    );
    let own = Names(vec!["m", "n", "o"]).item_at(2);
    println!("own {:?}", own.as_ref().map(|item| item.0));
    drop(own);
    println!(
        "{} {:?}",
        Names(vec!["k", "j"]).joined("+"),
        1_usize.pick(louds(&["first", "second", "third"]))
    );
    let plain = Plain(7);
    println!(
        "{} {:?} {:?} {:?}",
        plain.scaled::<2>(),
        plain.padded::<3>(),
        through(&plain),
        through(&Offset(4))
    );
    println!(
        "{} {}",
        handed_on::<Plain, 6>(&plain),
        handed_on::<Offset, 6>(&Offset(2))
    );
    let taken: fn(&Plain) -> u32 = Plain::scaled::<4>;
    let increased = Increased::<{ Increment { amount: 5 } }>(7);
    println!(
        "{} {} {} {}",
        taken(&plain),
        Stepped::<5>::stepped::<3>(&plain),
        increased.scaled::<2>(),
        structural(&increased)
    );
    gauged();
}
