//! A dependency with functions set aside for an island. A package that reaches them compiles
//! them into its own island, which is the program's: there is one copy of their statics. A
//! generic one is instantiated there by what names it, at its own types.

use std::sync::atomic::{AtomicU32, Ordering};

use fixtures_islands_hosted_dependency::Map;
use fixtures_islands_sealed_dependency::Sample;

/// Makes a raw pointer, which is what sets the function around it aside.
macro_rules! set_aside {
    () => {
        let _ = std::ptr::null::<u8>().wrapping_add(0);
    };
}

pub mod converting;

static TOTAL: AtomicU32 = AtomicU32::new(0);

/// A dependency-owned value whose bytes cross into the program's island.
pub struct Parcel {
    pub count: u32,
    pub label: String,
}

/// Adds `value` to a total the island keeps, and gives the total.
pub fn tally(value: u32) -> u32 {
    set_aside!();
    TOTAL.fetch_add(value, Ordering::Relaxed) + value
}

pub fn checksum(bytes: &[u8]) -> u64 {
    set_aside!();
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash: u64, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Changes a dependency-owned value in the island and gives it back.
pub fn update(mut parcel: Parcel) -> Parcel {
    set_aside!();
    parcel.count += 1;
    parcel.label.push('!');
    parcel
}

/// Takes every sample of a map. The map is one crate's and the sample another's, neither of which
/// knows the other, and a crate that hands such a map to its own island writes the same codec.
pub fn taken(samples: Map<String, Sample>, names: &[&str]) -> Map<String, Sample> {
    set_aside!();
    let mut taken = samples;
    for name in names {
        taken.insert((*name).to_owned(), Sample::new(1).take());
    }
    taken
}

/// Sums values of any width the island widens, which no export can take: the crate that names it
/// instantiates it in its island.
pub fn summed<T: Copy + Into<u64>>(values: &[T]) -> u64 {
    set_aside!();
    values.iter().map(|value| (*value).into()).sum()
}

/// Keeps a label for as long as the program runs, which no export can lend it: the crate that
/// names it calls it from its island.
pub fn stamped(label: &'static str) -> usize {
    set_aside!();
    label.len()
}

/// Names the system allocator, which nothing translated has: the function cannot be translated,
/// so a crate that calls it calls it from its island, where this crate is compiled as it is.
pub fn allocator(word: &str) -> String {
    format!("{word} {:?}", std::alloc::System)
}

/// A receipt whose stamp only this crate can name: a crate that hands one to its own island
/// writes its codec into this crate's island, beside this crate's own island functions.
#[derive(Debug, Clone, PartialEq)]
pub struct Receipt {
    pub total: u32,
    stamp: u64,
}

impl Receipt {
    pub fn new(total: u32) -> Receipt {
        Receipt {
            total,
            stamp: u64::from(total) * 7,
        }
    }

    pub fn stamp(&self) -> u64 {
        self.stamp
    }
}

/// Plain data generic over what it holds, which no island function of this crate names: a
/// crate that hands one to its own island writes its codec.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wrapped<T>(pub T);

/// A reading that requires what it holds to be copied, which its codec requires too.
#[derive(Debug, Clone, PartialEq)]
pub enum Reading<T>
where
    T: Copy,
{
    Missing,
    Exact(T),
    Between { low: T, high: T },
}

impl Parcel {
    /// Describes the parcel in any unit, in the island of the crate that names it.
    pub fn weighed<U: std::fmt::Display>(&self, unit: U) -> String {
        set_aside!();
        format!("{} {unit} of {}", self.count, self.label)
    }
}

/// Translated, since nothing in it needs an island.
pub fn label(value: u32) -> String {
    format!("total {value}")
}

/// What a sampler draws from.
pub trait Source {
    fn draw(&mut self) -> u32;
}

/// Draws each number after the last.
pub struct Counting(pub u32);

impl Source for Counting {
    fn draw(&mut self) -> u32 {
        self.0 += 1;
        self.0
    }
}

pub trait Sampler {
    type Made;

    fn sample<From: Source>(&self, source: &mut From) -> Self::Made;
}

/// A type that names its sampler: what runs that only in the island runs this there too.
pub trait Sampled: Sized {
    type Sampler: Sampler<Made = Self> + Default;
}

#[derive(Default)]
pub struct Direct;

impl Sampler for Direct {
    type Made = u32;

    fn sample<From: Source>(&self, source: &mut From) -> u32 {
        source.draw()
    }
}

impl Sampled for u32 {
    type Sampler = Direct;
}

#[derive(Default)]
pub struct Aside;

impl Sampler for Aside {
    type Made = u64;

    fn sample<From: Source>(&self, source: &mut From) -> u64 {
        set_aside!();
        u64::from(source.draw()) << 32
    }
}

impl Sampled for u64 {
    type Sampler = Aside;
}

pub fn sampled<Made: Sampled, From: Source>(source: &mut From) -> Made {
    Made::Sampler::default().sample(source)
}

/// What takes turns, of a kind that is generic at how many there are and what each gives.
pub trait Turning<Held> {
    fn turn(&mut self, held: Held) -> (u32, Held);
}

/// An order that names what takes its turns.
pub trait Order {
    type Turns<const COUNT: u32, Held: Copy + Default>: Turning<Held> + Default;
}

/// Counts to `COUNT` and starts again.
#[derive(Default)]
pub struct Rotating<const COUNT: u32, Held> {
    next: u32,
    last: Held,
}

impl<const COUNT: u32, Held: Copy + Default> Turning<Held> for Rotating<COUNT, Held> {
    fn turn(&mut self, held: Held) -> (u32, Held) {
        let turn = self.next;
        self.next = (turn + 1) % COUNT;
        (turn, std::mem::replace(&mut self.last, held))
    }
}

pub struct Fair;

impl Order for Fair {
    type Turns<const COUNT: u32, Held: Copy + Default> = Rotating<COUNT, Held>;
}

#[derive(Default)]
pub struct First;

impl<Held> Turning<Held> for First {
    fn turn(&mut self, held: Held) -> (u32, Held) {
        set_aside!();
        (0, held)
    }
}

pub struct Biased;

impl Order for Biased {
    type Turns<const COUNT: u32, Held: Copy + Default> = First;
}

/// The turns four calls of three take.
pub fn turns<Kind: Order>(held: u8) -> Vec<(u32, u8)> {
    let mut turning = Kind::Turns::<3, u8>::default();
    (0..4).map(|added| turning.turn(held + added)).collect()
}

/// What writes numbers, as serde_json's `Formatter` does: its provided method only an island
/// runs, which generic code of the crate calls of a type that takes it and of one that overrides
/// it.
pub trait Writes {
    fn number(&mut self, out: &mut String, value: u32) {
        set_aside!();
        out.push_str(&value.to_string());
    }

    fn open(&mut self, out: &mut String) {
        out.push('[');
    }
}

pub struct Compact;

impl Writes for Compact {}

pub struct Loud;

impl Writes for Loud {
    fn number(&mut self, out: &mut String, value: u32) {
        out.push_str(&format!("<{value}>"));
    }
}

/// Writes lists through what it is generic over.
pub struct Lister<W> {
    writes: W,
    out: String,
}

impl<W: Writes> Lister<W> {
    pub fn new(writes: W) -> Self {
        Lister {
            writes,
            out: String::new(),
        }
    }

    pub fn list(mut self, values: &[u32]) -> String {
        self.writes.open(&mut self.out);
        for value in values {
            self.writes.number(&mut self.out, *value);
        }
        self.out
    }
}

/// A closure of the crate's, which a crate with islands calls as its own code.
pub fn adding(by: u32) -> impl Fn(u32) -> u32 {
    move |value| value + by
}

/// A width that names others, each of which names it in turn.
pub trait Width {
    type Half: Width;
    type Double: Width;
    type Signed: Width;
    type Unsigned: Width;

    fn bits() -> u32;
}

macro_rules! widths {
    ($($width:ty: $half:ty, $double:ty, $signed:ty, $unsigned:ty;)*) => {
        $(
            impl Width for $width {
                type Half = $half;
                type Double = $double;
                type Signed = $signed;
                type Unsigned = $unsigned;

                fn bits() -> u32 {
                    <$width>::BITS
                }
            }
        )*
    };
}

widths! {
    u8: u8, u16, i8, u8;
    i8: i8, i16, i8, u8;
    u16: u8, u32, i16, u16;
    i16: i8, i32, i16, u16;
    u32: u16, u32, i32, u32;
    i32: i16, i32, i32, u32;
}

/// Makes a function of `Of` a value and hands what it gives to what cannot be translated, which
/// this cannot be either: a crate that calls it does so from its island alone.
pub fn allocated_bits<Of: Width>() -> String {
    let bits: fn() -> u32 = Of::bits;
    allocator(&format!("{} bits", bits()))
}

/// The width of `Of`, half it and double it.
pub fn around<Of: Width>() -> [u32; 3] {
    [
        Of::bits(),
        <Of::Signed as Width>::Half::bits(),
        <Of::Unsigned as Width>::Double::bits(),
    ]
}
