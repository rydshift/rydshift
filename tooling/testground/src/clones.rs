//! Covers: fixtures::builtin_copy_witnesses, fixtures::clone_drops, fixtures::clone_panics,
//! fixtures::cloned_conversions.
//! Clones, each element by its own `Clone` in order: of a vector, a repetition, a tuple through
//! a generic witness, a map, a heap, a join, what the standard `From`s clone from a borrow, and
//! boxed text alone and as a field a derived `Clone` clones;
//! a clone that panics part way drops the clones already made, as Rust's guards do. The
//! compiler's own `Copy` of a closure, a function pointer and `!`.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BinaryHeap, HashMap};
use std::rc::Rc;
use std::sync::Arc;

use crate::kit::{Cloned, panic_on};

/// Text borrowed or boxed, cloned field by field.
#[derive(Clone, PartialEq, Debug)]
enum Held<'a> {
    Borrowed(&'a str),
    Owned(Box<str>),
}

fn duplicate<Value: Clone>(value: &Value) -> Value {
    value.clone()
}

fn twice<T: Copy>(value: T) -> (T, T) {
    (value, value)
}

#[derive(Clone, Debug)]
struct Point {
    x: i32,
}

fn copies() {
    let offset = 4_u32;
    let (first, second) = twice(move |value: u32| value + offset);
    let pointer: fn(u32) -> u32 = |value| value * 3;
    let (third, fourth) = twice(pointer);
    println!("{} {} {} {}", first(1), second(2), third(2), fourth(5));
}

fn collections() {
    let original = vec![Cloned(1), Cloned(2)];
    let copied = original.clone();
    let generic = duplicate(&original);
    println!("cloned {} {}", copied.len(), generic.len());
    drop((generic, copied, original));
    let repeated = vec![Cloned(3); 3];
    let none: Vec<Cloned> = vec![Cloned(4); 0];
    let sliced = [Cloned(5)].to_vec();
    println!(
        "repeated {} {} {}",
        repeated.len(),
        none.len(),
        sliced.len()
    );
    drop((repeated, sliced));
    let nested = vec![vec![1, 2], vec![3]];
    let mut nested_copy = nested.to_vec();
    nested_copy[0].push(9);
    let points = [Point { x: 1 }, Point { x: 2 }];
    let mut moved = points.to_vec();
    moved[1].x = 7;
    println!("{nested:?} {nested_copy:?} {points:?} {moved:?}");
    let cell = Cell::new(1);
    duplicate(&&cell).set(7);
    println!("cell {}", cell.get());
    let tuple = (Cloned(6), Cloned(7), Cloned(8));
    let copied = duplicate(&tuple);
    println!("tuple witness cloned");
    drop(copied);
    drop(tuple);
}

fn conversions() {
    let mut array: [i32; 2] = [1, 2];
    let mut copied: Vec<i32> = Vec::from(&array);
    copied.push(4);
    array[0] = 0;
    let from_mut_array: Vec<i32> = Vec::from(&mut array);
    println!(
        "{array:?} {copied:?} {} {from_mut_array:?} {}",
        copied.capacity(),
        from_mut_array.capacity()
    );
    let source = vec![Cloned(11), Cloned(12)];
    let slice: &[Cloned] = &source;
    let from_slice: Vec<Cloned> = Vec::from(slice);
    let into: Vec<Cloned> = slice.into();
    println!("{from_slice:?} {} {into:?}", from_slice.capacity());
    let mut buffer = [5, 6];
    let mut from_mut: Vec<i32> = Vec::from(&mut buffer[..]);
    from_mut.push(7);
    let bytes: Vec<u8> = Vec::from("hi");
    println!("{buffer:?} {from_mut:?} {bytes:?} {}", bytes.capacity());
    let borrowed: Cow<[Cloned]> = Cow::Borrowed(&[Cloned(13)]);
    let owned: Vec<Cloned> = Vec::from(borrowed);
    let kept: Cow<[i32]> = Cow::Owned(Vec::with_capacity(8));
    let from_owned: Vec<i32> = Vec::from(kept);
    let boxed: Box<[Cloned]> = Box::from(Cow::Borrowed(&[Cloned(14)][..]));
    let shared: Rc<[i32]> = Rc::from(Cow::Owned(vec![5, 6]));
    let string: String = String::from(Cow::Borrowed("cow"));
    let boxed_text: Box<str> = Box::from(Cow::Borrowed("boxed cow"));
    println!(
        "{owned:?} {} {boxed:?} {shared:?} {string} {boxed_text}",
        from_owned.capacity()
    );
    let text = String::from("abc");
    let mut cloned = String::from(&text);
    cloned.push('d');
    let mut owned = String::from("xy");
    let from_mut = String::from(owned.as_mut_str());
    let boxed: Box<str> = Box::from(owned.as_mut_str());
    let from_string: Box<str> = Box::from(String::from("boxed"));
    println!("{text} {cloned} {from_mut} {boxed} {from_string}");
    let mut cloned_box = from_string.clone();
    cloned_box.make_ascii_uppercase();
    let held = Held::Owned(from_string);
    let copied = held.clone();
    println!(
        "{cloned_box} {copied:?} {} {:?}",
        copied == held,
        Held::Borrowed("lent").clone()
    );
    let shared: Rc<str> = Rc::from("shared");
    let atomic: Arc<str> = Arc::from("arc");
    let owned_shared: Rc<str> = Rc::from(String::from("owned"));
    let atomic_owned: Arc<str> = Arc::from(String::from("arc owned"));
    let from_box: Rc<str> = Rc::from(Box::<str>::from("boxed"));
    println!(
        "{shared} {atomic} {owned_shared} {atomic_owned} {from_box} {}",
        shared.len()
    );
    let from_vector: Rc<[i32]> = Rc::from(vec![1, 2]);
    let borrowed_shared: Rc<[Cloned]> = Rc::from(&source[..]);
    let from_array: Rc<[i32]> = Rc::from([3, 4]);
    let atomic_array: Arc<[i32]> = Arc::from([5, 6]);
    let from_boxed: Rc<[i32]> = Rc::from(Box::<[i32]>::from([7, 8]));
    let boxed_slice: Box<[Cloned]> = Box::from(&source[..]);
    println!(
        "{from_vector:?} {borrowed_shared:?} {from_array:?} {atomic_array:?} {from_boxed:?} {boxed_slice:?}"
    );
    let array: [i32; 3] = <[i32; 3]>::from((1, 2, 3));
    let single: [String; 1] = <[String; 1]>::from((String::from("one"),));
    let tuple: (i32, i32) = <(i32, i32)>::from([7, 8]);
    let texts: (String, String) = [String::from("a"), String::from("b")].into();
    let lone: (u8,) = [9].into();
    println!("{array:?} {single:?} {tuple:?} {texts:?} {lone:?}");
    let held = Some(String::from("held"));
    let borrowed_option: Option<&String> = Option::from(&held);
    let mut changed = Some(1);
    if let Some(value) = Option::<&mut i32>::from(&mut changed) {
        *value += 1;
    }
    let mut vector = Some(vec![1]);
    if let Some(lent) = Option::<&mut Vec<i32>>::from(&mut vector) {
        lent.push(2);
    }
    println!("{borrowed_option:?} {changed:?} {vector:?}");
}

pub fn main() {
    copies();
    collections();
    conversions();
    println!("end");
}

#[expect(
    unreachable_code,
    clippy::diverging_sub_expression,
    reason = "`!` handed to generic code bound by `Copy`"
)]
pub fn panic_case_never_copied() {
    let _pair = twice(panic!("never copied"));
}

pub fn panic_case_vec_clone() {
    let original = vec![Cloned(1), Cloned(0), Cloned(2)];
    let copied = original.clone();
    println!("cloned {}", copied.len());
}

pub fn panic_case_generic_vec_clone() {
    let _copied = duplicate(&vec![Cloned(1), Cloned(0), Cloned(2)]);
}

pub fn panic_case_repeat() {
    let repeated = vec![Cloned(0); 2];
    println!("repeated {}", repeated.len());
}

pub fn panic_case_step_by_zero() {
    let stepped = vec![Cloned(1)].into_iter().step_by(std::hint::black_box(0));
    println!("stepped {}", stepped.count());
}

pub fn panic_case_to_vec() {
    let values = [Cloned(1), Cloned(2), Cloned(3)];
    panic_on(2);
    let _copy = values.to_vec();
}

pub fn panic_case_from_elem() {
    let value = Cloned(5);
    let _made = Vec::from([value.clone(), value.clone()]);
    panic_on(5);
    let _filled = vec![value; 4];
}

pub fn panic_case_tuple_clone_witness() {
    let tuple = (Cloned(1), Cloned(2), Cloned(3));
    panic_on(3);
    let _copy = duplicate(&tuple);
}

pub fn panic_case_hash_map_clone() {
    let map = HashMap::from([(1, Cloned(10))]);
    panic_on(10);
    let _copy = map.clone();
}

pub fn panic_case_btree_map_clone() {
    let map: BTreeMap<u32, Cloned> = (0..30).map(|id| (id, Cloned(id + 100))).collect();
    panic_on(120);
    let _copy = map.clone();
}

pub fn panic_case_binary_heap_clone() {
    let values = BinaryHeap::from([Cloned(1), Cloned(2), Cloned(3)]);
    panic_on(2);
    let _copy = values.clone();
}

pub fn panic_case_concat() {
    let parts = [vec![Cloned(1)], vec![Cloned(2), Cloned(3)]];
    panic_on(3);
    let _joined = parts.concat();
}

pub fn panic_case_join() {
    let parts = [vec![Cloned(1)], vec![Cloned(2), Cloned(3)]];
    let separator = Cloned(4);
    panic_on(3);
    let _joined = parts.join(&separator);
}

/// A clone of a cell mutably borrowed panics where the boxed slice's clone calls it.
pub fn panic_case_boxed_slice_clone() {
    let cells = [RefCell::new(1), RefCell::new(2)];
    let _borrow = cells[1].borrow_mut();
    let _boxed: Box<[RefCell<i32>]> = Box::from(&cells[..]);
}

/// The same of a shared slice, which `from_iter_exact` clones through `Cloned`.
pub fn panic_case_shared_slice_clone() {
    let cells = [RefCell::new(1)];
    let _borrow = cells[0].borrow_mut();
    let _shared: Rc<[RefCell<i32>]> = Rc::from(&cells[..]);
}

/// And of a vector, which `to_vec` clones.
pub fn panic_case_vector_from_array() {
    let cells = [RefCell::new(1)];
    let _borrow = cells[0].borrow_mut();
    let _vector: Vec<RefCell<i32>> = Vec::from(&cells);
}
