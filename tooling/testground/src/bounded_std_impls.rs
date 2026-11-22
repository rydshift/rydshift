//! Covers: fixtures::bound_std_impls.
//!
//! Impls of the standard library's that a bound hands generic code: `From` of a float, an
//! atomic, a cell, a `char` and a collection, an array or a borrow of one tried from a mutable
//! slice, `String` and `Cow<str>` appended to by `+` and `+=`, a supertrait of a bound
//! (`PartialEq` of `PartialOrd` and `Ord`, `Clone` of `Copy`, `Debug` and `Display` of `Error`,
//! `Iterator` of its extensions, `Read` of `BufRead`), clones of iterators, and `AsRef` and
//! `AsMut` of a mutable borrow of an array, a vector or a string.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::fmt::{Debug, Display};
use std::io::BufRead;
use std::ops::{Add, AddAssign};

fn converted<T: From<bool> + Debug>() -> T {
    T::from(true)
}

fn made_from<A, B: From<A> + Debug>(value: A) -> String {
    format!("{:?}", B::from(value))
}

fn tried<'a, T: TryFrom<&'a mut [i32]>>(slice: &'a mut [i32]) -> Option<T> {
    T::try_from(slice).ok()
}

fn conversions() {
    println!("{:?} {:?}", converted::<f64>(), converted::<f32>());
    println!("{}", made_from::<u8, std::sync::atomic::AtomicU8>(3));
    println!("{}", made_from::<bool, std::sync::atomic::AtomicBool>(true));
    println!("{}", made_from::<u8, char>(65));
    println!("{}", made_from::<char, u64>('b'));
    println!("{}", made_from::<u8, std::cell::Cell<u8>>(4));
    println!(
        "{}",
        made_from::<[u8; 4], std::net::Ipv4Addr>([10, 0, 0, 1])
    );
    println!(
        "{}",
        made_from::<Vec<u8>, std::collections::BinaryHeap<u8>>(vec![7, 8])
    );
    let mut numbers = [1, 2];
    println!("{:?}", tried::<&mut [i32; 2]>(&mut numbers));
    println!("{:?}", tried::<&mut [i32; 3]>(&mut numbers));
    println!("{:?}", tried::<[i32; 2]>(&mut numbers));
    println!("{:?}", tried::<[i32; 1]>(&mut numbers));
    if let Some(lent) = tried::<&mut [i32; 2]>(&mut numbers) {
        lent[0] = 7;
    }
    println!("{numbers:?}");
}

fn exclaimed<T: Add<&'static str, Output = T> + Display>(value: T) -> T {
    value + "!"
}

fn appended<T: AddAssign<&'static str> + Display>(mut value: T) -> T {
    value += "?";
    value
}

fn joined<T: Add<U, Output = T>, U>(value: T, other: U) -> T {
    value + other
}

fn joined_in_place<T: AddAssign<U>, U>(mut value: T, other: U) -> T {
    value += other;
    value
}

/// Whether a `Cow` borrows, and the capacity of what it owns.
#[expect(
    clippy::ptr_arg,
    reason = "the fixture reads which variant the `Cow` is"
)]
fn held(text: &Cow<'_, str>) -> String {
    match text {
        Cow::Borrowed(_) => String::from("borrowed"),
        Cow::Owned(owned) => format!("owned {}", owned.capacity()),
    }
}

fn operators() {
    let shown = exclaimed(Cow::Borrowed("hi"));
    println!("{shown} {}", held(&shown));
    println!("{}", exclaimed(String::from("hey")));
    let asked = appended(Cow::Borrowed("ho"));
    println!("{asked} {}", held(&asked));
    println!("{}", appended(String::from("hu")));
    let empty = joined(Cow::Borrowed(""), "only");
    println!("{empty} {}", held(&empty));
    let unchanged = joined(Cow::Borrowed("kept"), "");
    println!("{unchanged} {}", held(&unchanged));
    let both = joined(Cow::Borrowed("a"), Cow::Borrowed("b"));
    println!("{both} {}", held(&both));
    let mut owned = String::with_capacity(16);
    owned.push('c');
    let grown = joined(Cow::<str>::Owned(owned), Cow::<str>::Borrowed("d"));
    println!("{grown} {}", held(&grown));
    let assigned = joined_in_place(Cow::Borrowed("e"), Cow::Borrowed("f"));
    println!("{assigned} {}", held(&assigned));
    println!("{}", joined_in_place(String::from("g"), "h"));
    let mut direct = Cow::Borrowed("i");
    direct += "j";
    direct += Cow::Borrowed("k");
    println!("{direct} {}", held(&direct));
    let added = Cow::Borrowed("l") + "m";
    println!("{added} {}", held(&added));
}

fn equal<T: PartialOrd>(first: &T, second: &T) -> (bool, bool) {
    (first == second, first != second)
}

fn ordered<T: Ord>(first: &T, second: &T) -> (bool, Option<std::cmp::Ordering>) {
    (first == second, first.partial_cmp(second))
}

#[expect(
    clippy::clone_on_copy,
    reason = "the fixture clones by the `Clone` a `Copy` bound implies"
)]
fn copied<T: Copy>(value: &T) -> T {
    value.clone()
}

fn described<E: std::error::Error>(error: &E) -> String {
    format!("{error} / {error:?}")
}

fn from_back<I: DoubleEndedIterator<Item = u8>>(mut items: I) -> Vec<u8> {
    let first = items.next();
    let mut rest: Vec<u8> = items.collect();
    rest.extend(first);
    rest
}

fn measured<I: ExactSizeIterator<Item = u8>>(items: I) -> Vec<u8> {
    items.map(|item| item.saturating_mul(2)).collect()
}

fn fused<I: std::iter::FusedIterator<Item = u8>>(items: I) -> usize {
    items.count()
}

fn read_through<R: BufRead>(mut reader: R) -> (usize, Vec<u8>) {
    let mut bytes = [0_u8; 2];
    let read = reader.read(&mut bytes).unwrap_or_default();
    (read, bytes.to_vec())
}

fn supertraits() {
    println!("{:?} {:?}", equal(&1, &1), equal(&f64::NAN, &f64::NAN));
    println!("{:?} {:?}", ordered(&"a", &"b"), ordered(&2_u8, &2));
    println!("{} {:?}", copied(&3_u8), copied(&(4_i64, 'x')));
    println!("{}", described(&std::fmt::Error));
    println!("{:?}", from_back(vec![1_u8, 2, 3].into_iter()));
    println!("{:?}", measured(vec![4_u8, 5].into_iter()));
    println!("{}", fused(vec![1_u8, 2].into_iter()));
    println!("{:?}", read_through(&b"abc"[..]));
}

fn copy_of<T: Clone>(value: &T) -> T {
    value.clone()
}

fn peeked<I: Iterator<Item = u8> + Clone>(items: I) -> (Vec<u8>, Vec<u8>) {
    let mut peekable = items.peekable();
    let first = peekable.peek().copied();
    let copy = copy_of(&peekable);
    (copy.collect(), first.into_iter().chain(peekable).collect())
}

fn iterator_clones() {
    let tree: BTreeMap<u8, char> = BTreeMap::from([(1, 'a'), (2, 'b')]);
    let map: HashMap<u8, char> = HashMap::from([(3, 'c')]);
    println!("{:?}", copy_of(&tree.keys()).collect::<Vec<_>>());
    println!("{:?}", copy_of(&tree.values()).collect::<Vec<_>>());
    println!("{:?}", copy_of(&tree.range(2..)).collect::<Vec<_>>());
    println!("{:?}", copy_of(&tree.iter()).collect::<Vec<_>>());
    println!("{:?}", copy_of(&map.keys()).collect::<Vec<_>>());
    println!("{:?}", copy_of(&map.iter()).collect::<Vec<_>>());
    println!("{:?}", peeked(vec![1_u8, 2].into_iter()));
    println!("{:?}", copy_of(&"ab".chars()).collect::<String>());
    println!("{:?}", copy_of(&(0_u8..5).step_by(2)).collect::<Vec<_>>());
}

fn viewed<S: AsRef<[i32]>>(source: S) -> usize {
    source.as_ref().len()
}

fn changed<S: AsMut<[i32]>>(mut source: S) -> usize {
    if let Some(first) = source.as_mut().first_mut() {
        *first = first.saturating_add(10);
    }
    source.as_mut().len()
}

fn texts<S: AsRef<str>>(source: S) -> usize {
    source.as_ref().len()
}

fn bytes<S: AsRef<[u8]>>(source: S) -> usize {
    source.as_ref().len()
}

#[expect(
    clippy::needless_borrows_for_generic_args,
    reason = "the fixture views a mutable borrow of a string as text"
)]
fn views() {
    let mut pair = [1, 2];
    println!("{} {}", viewed(&mut pair), changed(&mut pair));
    let mut numbers = vec![1, 2, 3];
    println!("{} {}", viewed(&mut numbers), changed(&mut numbers));
    let mut text = String::from("abc");
    println!("{} {}", texts(&mut text), bytes(&mut text));
    println!("{}", texts(text.as_mut_str()));
    println!("{pair:?} {numbers:?}");
}

pub fn main() {
    conversions();
    operators();
    supertraits();
    iterator_clones();
    views();
}
