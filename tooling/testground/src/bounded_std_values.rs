//! Covers: fixtures::bound_std_values.
//!
//! More impls of the standard library's that a bound hands generic code: `Default` of a tuple,
//! the unit, a `char`, operating-system text, a path, borrows of text and slices, an array, boxed
//! text and slices, and the empty and slice iterators; `From` among the standard library's
//! values; operators of spans, wrapped and saturating integers, addresses and sets, and ones with
//! an operand of another type; `Borrow` and `BorrowMut` of a mutable borrow of an array, a
//! vector, a string and a `str`; and `PartialEq` of `Eq`, `PartialOrd` of `Ord` and `Iterator` of
//! its extensions, one of them generic code's own bound handed on.

use std::borrow::{Borrow, BorrowMut, Cow};
use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
use std::ffi::OsString;
use std::fmt::Debug;
use std::hash::Hash;
use std::iter::FusedIterator;
use std::net::{IpAddr, Ipv4Addr};
use std::num::{NonZero, Saturating, Wrapping};
use std::ops::{Add, BitAnd, BitOr, Div, Mul, Not, Rem, Shl, SubAssign};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

fn made<T: Default>() -> T {
    T::default()
}

fn defaults() {
    let pair: (u8, String) = made();
    let triple: (bool, char, Option<u8>) = made();
    let unit: () = made();
    let character: char = made();
    println!("{pair:?} {triple:?} {unit:?} {character:?}");
    let os: OsString = made();
    let path: PathBuf = made();
    let text: &str = made();
    let bytes: &[u8] = made();
    println!("{os:?} {path:?} {text:?} {bytes:?}");
    let lent: &mut [u8] = made();
    let lent_text: &mut str = made();
    println!(
        "{lent:?} {} {lent_text:?} {}",
        lent.len(),
        lent_text.is_empty()
    );
    let array: [u16; 3] = made();
    let boxed: Box<str> = made();
    let elements: Box<[u8]> = made();
    println!("{array:?} {boxed:?} {elements:?}");
    let empty: std::iter::Empty<u8> = made();
    let walked: std::slice::Iter<'static, u8> = made();
    println!("{empty:?} {walked:?} {}", walked.len());
}

fn made_from<A, B: From<A> + Debug>(value: A) -> String {
    format!("{:?}", B::from(value))
}

fn conversions() {
    println!("{}", made_from::<char, String>('x'));
    println!("{}", made_from::<&str, Box<str>>("boxed"));
    println!("{}", made_from::<String, Rc<str>>(String::from("shared")));
    println!("{}", made_from::<Vec<u8>, Box<[u8]>>(vec![1, 2]));
    println!("{}", made_from::<&[u8], Vec<u8>>(&[3, 4]));
    println!("{}", made_from::<[u8; 2], VecDeque<u8>>([5, 6]));
    println!(
        "{}",
        made_from::<[(u8, char); 2], BTreeMap<u8, char>>([(2, 'b'), (1, 'a')])
    );
    println!("{}", made_from::<String, Vec<u8>>(String::from("hi")));
    println!("{}", made_from::<&str, Cow<'static, str>>("cow"));
    println!(
        "{}",
        made_from::<Cow<'static, str>, String>(Cow::Borrowed("owned"))
    );
    println!("{}", made_from::<u8, Option<u8>>(7));
    println!("{}", made_from::<bool, i32>(true));
    println!("{}", made_from::<u16, f32>(300));
    println!("{}", made_from::<NonZero<u8>, u8>(NonZero::<u8>::MIN));
    println!("{}", made_from::<Ipv4Addr, u32>(Ipv4Addr::new(1, 2, 3, 4)));
    println!("{}", made_from::<u32, Ipv4Addr>(0x0a00_0001));
    println!("{}", made_from::<Ipv4Addr, IpAddr>(Ipv4Addr::LOCALHOST));
    println!("{}", made_from::<&str, OsString>("os"));
    println!("{}", made_from::<String, PathBuf>(String::from("a/b")));
}

fn summed<T: Add<U>, U>(left: T, right: U) -> T::Output {
    left + right
}

fn product<T: Mul<U>, U>(left: T, right: U) -> T::Output {
    left * right
}

fn quotient<T: Div<U>, U>(left: T, right: U) -> T::Output {
    left / right
}

fn remainder<T: Rem<U>, U>(left: T, right: U) -> T::Output {
    left % right
}

fn shifted<T: Shl<U>, U>(left: T, right: U) -> T::Output {
    left << right
}

fn masked<T: BitAnd<U>, U>(left: T, right: U) -> T::Output {
    left & right
}

fn joined<T: BitOr<U>, U>(left: T, right: U) -> T::Output {
    left | right
}

fn inverted<T: Not>(value: T) -> T::Output {
    !value
}

fn reduced<T: SubAssign<U>, U>(mut value: T, other: U) -> T {
    value -= other;
    value
}

fn operators() {
    println!(
        "{:?} {:?}",
        product(Duration::from_millis(1500), 3_u32),
        product(2_u32, Duration::from_secs(4))
    );
    println!("{:?}", quotient(Duration::from_secs(7), 2_u32));
    let five = NonZero::<u32>::MIN.saturating_add(4);
    println!("{} {}", quotient(17_u32, five), remainder(17_u32, five));
    println!(
        "{:?} {:?}",
        shifted(Wrapping(0x81_u8), 1_usize),
        inverted(Wrapping(5_i8))
    );
    println!(
        "{:?} {:?}",
        masked(Wrapping(0b1100_u8), Wrapping(0b1010)),
        joined(Saturating(3_u8), Saturating(4))
    );
    println!("{:?}", summed(Saturating(250_u8), Saturating(10)));
    println!(
        "{:?} {:?}",
        masked(Ipv4Addr::new(10, 1, 2, 3), Ipv4Addr::new(255, 255, 0, 0)),
        inverted(Ipv4Addr::new(255, 0, 255, 0))
    );
    let left = BTreeSet::from([1, 2, 3]);
    let right = BTreeSet::from([2, 4]);
    println!("{:?} {:?}", joined(&left, &right), masked(&left, &right));
    println!(
        "{:?}",
        reduced(Duration::from_secs(5), Duration::from_millis(250))
    );
    println!("{:?} {:?}", summed(1.5_f64, &2.25), summed(&3_i32, 4));
}

fn borrowed<T: Borrow<U>, U: Debug + ?Sized>(value: T) -> String {
    format!("{:?}", value.borrow())
}

fn cleared<T: BorrowMut<U>, U: Debug + Default>(mut value: T) -> String {
    let before = format!("{:?}", value.borrow_mut());
    *value.borrow_mut() = U::default();
    before
}

fn shouted<T: BorrowMut<str>>(mut value: T) -> String {
    value.borrow_mut().make_ascii_uppercase();
    <T as Borrow<str>>::borrow(&value).to_owned()
}

fn exchanged<T: BorrowMut<U>, U>(mut value: T, other: U) -> U {
    std::mem::replace(value.borrow_mut(), other)
}

fn swapped_in<T: AsMut<U>, U>(mut value: T, other: &mut U) {
    std::mem::swap(value.as_mut(), other);
}

/// Objects the runtime holds as its own, written through a view generic code is handed: an
/// iterator, a deque and a vector cleared, replaced and swapped where the caller holds them.
fn written_objects() {
    let mut items = vec![1_u8, 2, 3].into_iter();
    let _first = items.next();
    println!(
        "{}",
        cleared::<&mut std::vec::IntoIter<u8>, std::vec::IntoIter<u8>>(&mut items)
    );
    println!("{:?} {}", items.next(), items.len());
    let mut more = vec![4_u8, 5].into_iter();
    let old = exchanged::<&mut std::vec::IntoIter<u8>, _>(&mut more, vec![6_u8].into_iter());
    println!(
        "{:?} {:?}",
        old.collect::<Vec<u8>>(),
        more.collect::<Vec<u8>>()
    );
    let mut deque = VecDeque::from([1, 2]);
    println!(
        "{}",
        cleared::<&mut VecDeque<i32>, VecDeque<i32>>(&mut deque)
    );
    println!("{deque:?}");
    let mut left = vec![7, 8];
    let mut right = vec![9];
    swapped_in::<&mut Vec<i32>, Vec<i32>>(&mut left, &mut right);
    println!("{left:?} {right:?}");
    let mut text = String::from("before");
    let old_text = exchanged::<&mut String, String>(&mut text, String::from("after"));
    println!("{old_text} {text}");
}

fn views() {
    let mut pair = [1, 2];
    println!("{}", borrowed::<&mut [i32; 2], [i32; 2]>(&mut pair));
    println!("{}", cleared::<&mut [i32; 2], [i32; 2]>(&mut pair));
    let mut numbers = vec![3, 4];
    println!("{}", borrowed::<&mut Vec<i32>, Vec<i32>>(&mut numbers));
    let mut text = String::from("abc");
    println!("{}", borrowed::<&mut String, String>(&mut text));
    println!("{}", borrowed::<&mut str, str>(text.as_mut_str()));
    println!("{}", shouted(text.as_mut_str()));
    println!("{}", cleared::<&mut String, String>(&mut text));
    println!("{pair:?} {numbers:?} {text:?}");
    written_objects();
}

fn same<T: Eq>(first: &T, second: &T) -> (bool, bool) {
    (first == second, first != second)
}

fn ordered<T: Ord>(first: &T, second: &T) -> (bool, bool, bool, std::cmp::Ordering) {
    (
        first < second,
        first >= second,
        first == second,
        first.cmp(second),
    )
}

fn largest<T: Ord + Copy>(items: &[T]) -> Option<T> {
    items.iter().copied().max()
}

fn distinct<T: Eq + Hash>(items: &[T]) -> usize {
    items.iter().collect::<HashSet<_>>().len()
}

fn hinted<I: ExactSizeIterator>(items: I) -> (usize, (usize, Option<usize>)) {
    (items.len(), items.size_hint())
}

fn rehinted<I: ExactSizeIterator<Item = String>>(items: I) -> (usize, (usize, Option<usize>)) {
    hinted(items)
}

fn taken_back<I: DoubleEndedIterator<Item = u8>>(items: I) -> Vec<u8> {
    items.rev().take(2).collect()
}

fn fused_twice<I: FusedIterator<Item = u8>>(mut items: I) -> Vec<Option<u8>> {
    vec![items.next(), items.next(), items.next()]
}

fn supertraits() {
    println!(
        "{:?} {:?}",
        same(&'a', &'a'),
        same(&String::from("x"), &String::from("y"))
    );
    println!("{:?} {:?}", ordered(&1_u8, &2), ordered(&"b", &"a"));
    println!("{:?} {:?}", largest(&[3_i64, 9, -2]), largest::<char>(&[]));
    println!("{}", distinct(&[1, 2, 1, 3]));
    println!("{:?}", hinted(vec![1_u8, 2, 3].into_iter()));
    println!(
        "{:?}",
        rehinted(vec![String::from("a"), String::from("b")].into_iter())
    );
    println!("{:?}", taken_back(vec![1_u8, 2, 3].into_iter()));
    println!("{:?}", fused_twice(vec![4_u8].into_iter()));
}

pub fn main() {
    defaults();
    conversions();
    operators();
    views();
    supertraits();
}
