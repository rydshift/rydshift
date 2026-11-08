//! Covers: fixtures::layout_queries, fixtures::composed_layouts.
//! Layouts: size, alignment and field offsets of `repr(C)` records, an enum, tuples, arrays, a
//! niche, a generic record's offset, a `dyn` value, slices and text, asked in nested functions
//! and closures too; and generic code that sorts types built of its parameters (tuples, arrays,
//! options, structs and enums of them, a trait method pairing its impl's parameter with its own,
//! a blanket impl calling another method at a type built of `Self`), each called at keys small
//! and wide, `Copy` and not, `Freeze` and not, so the sort Rust picks by layout shows in the order
//! of comparisons, with the names and identities of the types built.

use std::alloc::Layout;
use std::any::TypeId;
use std::cell::Cell;
use std::cmp::Ordering;
use std::fmt::Debug;
use std::marker::PhantomData;

pub trait Marker {
    fn marker(&self) -> u8;
}

impl Marker for u64 {
    fn marker(&self) -> u8 {
        7
    }
}

#[repr(C)]
pub struct Record {
    pub byte: u8,
    pub word: u32,
    pub tail: u16,
}

#[repr(C)]
pub struct GenericRecord<T> {
    pub byte: u8,
    pub value: T,
}

pub enum Choice {
    Empty,
    Byte(u8),
    Word(u32),
}

fn generic<T>(value: &T) -> (usize, usize, usize, usize) {
    (
        size_of::<T>(),
        align_of::<T>(),
        size_of_val(value),
        align_of_val(value),
    )
}

fn dynamic(value: &dyn Marker) -> (usize, usize) {
    (size_of_val(value), align_of_val(value))
}

fn sliced<T>(values: &[T]) -> (usize, usize) {
    (size_of_val(values), align_of_val(values))
}

fn generic_offset<T>() -> usize {
    std::mem::offset_of!(GenericRecord<T>, value)
}

fn through_nested_function() -> usize {
    fn inner() -> usize {
        align_of::<u64>()
    }
    inner()
}

fn queries() {
    let through_closure = || align_of::<u16>();
    println!(
        "{} {} {} {}",
        size_of::<Record>(),
        align_of::<Record>(),
        std::mem::offset_of!(Record, word),
        std::mem::offset_of!(Record, tail)
    );
    println!(
        "{} {} {:?} {:?} {:?}",
        size_of::<Choice>(),
        align_of::<Choice>(),
        generic(&(1_u8, 2_u32, 3_u16)),
        generic(&[1_u16, 2, 3, 4, 5]),
        generic(&Some(&9_u8))
    );
    let layout = Layout::new::<Option<&u8>>();
    let numbers = [1_u32, 2, 3, 4];
    println!(
        "{:?} {:?} {:?} {} {}",
        sliced(&numbers[1..]),
        sliced(&[(1_u8, 2_u16); 5]),
        sliced::<u64>(&[]),
        size_of_val("caf\u{e9}"),
        align_of_val("text")
    );
    println!(
        "{} {} {} {} {:?} {} {}",
        generic_offset::<u16>(),
        generic_offset::<u64>(),
        layout.size(),
        layout.align(),
        dynamic(&7_u64),
        through_nested_function(),
        through_closure()
    );
}

/// A small key that says when it is compared.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Logged(u32);

impl PartialOrd for Logged {
    fn partial_cmp(&self, other: &Logged) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Logged {
    fn cmp(&self, other: &Logged) -> Ordering {
        print!("{}-{} ", self.0, other.0);
        self.0.cmp(&other.0)
    }
}

/// A wide key that says when it is compared, and is not `Copy`.
#[derive(Clone, Debug, Eq, PartialEq)]
struct Wide(u64, [u64; 6]);

impl PartialOrd for Wide {
    fn partial_cmp(&self, other: &Wide) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Wide {
    fn cmp(&self, other: &Wide) -> Ordering {
        print!("{}-{} ", self.0, other.0);
        self.0.cmp(&other.0)
    }
}

/// A key that is not `Freeze`: it counts its comparisons in a cell it holds.
#[derive(Clone, Debug)]
struct Counted(u32, Cell<u32>);

impl PartialEq for Counted {
    fn eq(&self, other: &Counted) -> bool {
        self.0 == other.0
    }
}

impl Eq for Counted {}

impl PartialOrd for Counted {
    fn partial_cmp(&self, other: &Counted) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Counted {
    fn cmp(&self, other: &Counted) -> Ordering {
        self.1.set(self.1.get().wrapping_add(1));
        print!("{}-{} ", self.0, other.0);
        self.0.cmp(&other.0)
    }
}

/// A struct of a parameter and a niche, as `Option<Tagged<T>>` lays out in it.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Tagged<T> {
    tag: bool,
    value: T,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Either<L, R> {
    Left(L),
    Right(R, u8),
}

fn keys<K>(key: impl Fn(u32) -> K) -> Vec<K> {
    [
        17, 3, 25, 8, 11, 30, 2, 19, 6, 14, 27, 1, 22, 9, 16, 4, 28, 12, 20, 5,
    ]
    .into_iter()
    .map(key)
    .collect()
}

fn built<K: Ord + Clone + Debug, V: Ord + Clone + Debug>(keys: &[K], values: &[V]) {
    let mut pairs: Vec<(K, V)> = keys.iter().cloned().zip(values.iter().cloned()).collect();
    pairs.sort();
    println!();
    pairs.sort_unstable_by(|left, right| right.cmp(left));
    println!();
    let mut arrays: Vec<[K; 2]> = keys.iter().map(|key| [key.clone(), key.clone()]).collect();
    arrays.sort_unstable();
    println!();
    let mut options: Vec<Option<Tagged<K>>> = keys
        .iter()
        .enumerate()
        .map(|(index, key)| {
            (index % 4 != 0).then(|| Tagged {
                tag: index % 3 == 0,
                value: key.clone(),
            })
        })
        .collect();
    options.sort();
    println!();
    let mut eithers: Vec<Either<K, V>> = keys
        .iter()
        .zip(values)
        .enumerate()
        .map(|(index, (key, value))| {
            if index % 2 == 0 {
                Either::Left(key.clone())
            } else {
                Either::Right(value.clone(), 3)
            }
        })
        .collect();
    eithers.sort_unstable();
    println!();
    let mut nested: Vec<((K, u8), Option<V>)> = keys
        .iter()
        .zip(values)
        .map(|(key, value)| ((key.clone(), 1), Some(value.clone())))
        .collect();
    nested.sort();
    println!();
    println!(
        "{:?} {:?}",
        PhantomData::<(K, [Option<V>; 3])>, PhantomData::<Either<Tagged<K>, (V,)>>
    );
    println!("first {:?} last {:?}", pairs.first(), eithers.last());
}

pub trait Arrange {
    fn arrange_with<U: Ord + Copy + Debug>(&mut self, extra: &[U]);
}

impl<T: Ord + Copy + Debug> Arrange for Vec<T> {
    fn arrange_with<U: Ord + Copy + Debug>(&mut self, extra: &[U]) {
        let mut pairs: Vec<(T, U)> = self.iter().copied().zip(extra.iter().copied()).collect();
        pairs.sort();
        println!();
        println!("arranged {pairs:?} as {:?}", PhantomData::<(U, T)>);
    }
}

fn arranged<A: Arrange, U: Ord + Copy + Debug>(arranging: &mut A, extra: &[U]) {
    arranging.arrange_with(extra);
}

trait Named {
    fn named_with<U: 'static>(&self) -> TypeId;
}

impl<T: 'static> Named for Vec<T> {
    fn named_with<U: 'static>(&self) -> TypeId {
        TypeId::of::<(T, U)>()
    }
}

fn named<N: Named>(named: &N) -> TypeId {
    named.named_with::<u8>()
}

/// Every iterator meets it; one method calls another of it at a type built of `Self`.
trait Ranked: Iterator + Sized {
    fn sorted_items(self) -> Vec<Self::Item>
    where
        Self::Item: Ord,
    {
        let mut items: Vec<Self::Item> = self.collect();
        items.sort();
        println!();
        items
    }

    fn sorted_positions(self) -> Vec<(usize, Self::Item)>
    where
        Self::Item: Ord,
    {
        self.enumerate()
            .map(|(index, item)| (index % 3, item))
            .sorted_items()
    }
}

impl<I: Iterator> Ranked for I {}

fn sorted<T: Ord>(values: &mut [T]) {
    values.sort();
}

pub fn main() {
    queries();
    let huge: &mut [[u8; 1 << 54]] = &mut [];
    sorted(huge);
    println!("huge {}", huge.len());
    let small = keys(|value| Logged(value % 9));
    let wide = keys(|value| Wide(u64::from(value % 6), [u64::from(value); 6]));
    let counted = keys(|value| Counted(value % 5, Cell::new(0)));
    built(&small, &small);
    built(&small, &wide);
    built(&wide, &counted);
    built(&counted, &small);
    let mut values: Vec<Logged> = keys(|value| Logged(value % 7));
    values.arrange_with(&keys(|value| u16::from(value % 3 == 0)));
    arranged(&mut values, &keys(|value| Logged(value % 4)));
    println!(
        "{} {}",
        named(&values) == TypeId::of::<(Logged, u8)>(),
        named(&values) == TypeId::of::<(Logged, u16)>()
    );
    let mut numbers: Vec<u64> = keys(u64::from);
    arranged(&mut numbers, &keys(|value| [value % 2, value % 5]));
    println!(
        "{:?}",
        keys(|value| Logged(value % 6))
            .into_iter()
            .sorted_positions()
    );
    println!(
        "{:?}",
        keys(|value| Wide(u64::from(value % 4), [0; 6]))
            .into_iter()
            .sorted_positions()
            .first()
    );
}
