//! Generic code that sorts types built of its parameters: tuples, arrays, options, structs and
//! enums of them, a trait's method that pairs its impl's parameter with its own, and a blanket
//! impl whose method calls another at a type built of `Self`. Each is called at keys small and large, `Copy` and
//! not, `Freeze` and not, so the sort Rust picks by the layout of what it sorts shows in the
//! order of the comparisons, and the names and identities of the types built are composed too.

use std::any::TypeId;
use std::cell::Cell;
use std::cmp::Ordering;
use std::fmt::Debug;
use std::marker::PhantomData;

/// A small key that says when it is compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
#[derive(Debug, Clone, PartialEq, Eq)]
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
#[derive(Debug, Clone)]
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
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Tagged<T> {
    tag: bool,
    value: T,
}

/// An enum of two parameters.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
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

/// Sorts what `K` and `V` build, each sort Rust picks by its layout, and names each type.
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
    println!("{:?}", PhantomData::<(K, [Option<V>; 3])>);
    println!("{:?}", PhantomData::<Either<Tagged<K>, (V,)>>);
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

/// A trait every iterator meets whose method calls another of it at a type built of `Self`, as
/// itertools' `position_minmax_by_key` calls `minmax_by_key` on `self.enumerate()`.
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
