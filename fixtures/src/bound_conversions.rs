//! The standard library's `From`, `Into` and `TryFrom` handed to generic code through a bound:
//! collections of arrays and vectors, text and boxed or shared text, elements given up or cloned,
//! a value in what holds it, `Cow`s, and arrays of slices, vectors and boxed slices, each called
//! directly as well.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::convert::TryFrom;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

fn made<S, T: From<S>>(source: S) -> T {
    T::from(source)
}

fn converted<S: Into<T>, T>(source: S) -> T {
    source.into()
}

fn tried<S, T: TryFrom<S>>(source: S) -> Result<T, T::Error> {
    T::try_from(source)
}

fn sorted<T: Ord + Clone>(values: impl IntoIterator<Item = T>) -> Vec<T> {
    let mut held: Vec<T> = values.into_iter().collect();
    held.sort();
    held
}

pub fn main() {
    let map: HashMap<u8, char> = made([(2u8, 'b'), (1, 'a')]);
    let tree: BTreeMap<u8, char> = made([(2u8, 'b'), (1, 'a')]);
    let set: HashSet<u8> = made([3u8, 1, 2]);
    let ordered: BTreeSet<u8> = converted([3u8, 1]);
    let deque: VecDeque<u8> = made(vec![1u8, 2]);
    let heap: BinaryHeap<u8> = made(vec![3u8, 9, 1]);
    println!(
        "{:?} {tree:?} {:?} {ordered:?} {deque:?} {} {:?}",
        sorted(map),
        sorted(set),
        deque.capacity(),
        heap.into_sorted_vec()
    );

    let text: String = made("text");
    let boxed: Box<str> = made(String::from("boxed"));
    let shared: Rc<str> = made("shared");
    let atomic: Arc<str> = converted(Box::<str>::from("atomic"));
    let bytes: Vec<u8> = made("ab");
    let owned_bytes: Vec<u8> = made(String::with_capacity(8));
    let from_cow: String = made(Cow::Borrowed("cow"));
    let rc_of_cow: Rc<str> = made(Cow::<str>::Owned(String::from("owned")));
    println!(
        "{text} {boxed} {shared} {atomic} {bytes:?} {} {from_cow} {rc_of_cow}",
        owned_bytes.capacity()
    );

    let vector: Vec<u8> = made([1u8, 2, 3]);
    let cloned: Vec<String> = made(&[String::from("x")][..]);
    let boxed_slice: Box<[u8]> = made(vec![4u8, 5]);
    let shared_slice: Rc<[u8]> = made(&[6u8, 7][..]);
    let from_boxed: Vec<u8> = made(Box::<[u8]>::from([8u8]));
    let borrowed: Cow<[u8]> = made(&[9u8][..]);
    let owned: Cow<[u8]> = made(vec![10u8]);
    let back: Vec<u8> = made(Cow::<[u8]>::Borrowed(&[11u8, 12]));
    println!(
        "{vector:?} {} {cloned:?} {boxed_slice:?} {shared_slice:?} {from_boxed:?} {} {} {back:?}",
        vector.capacity(),
        matches!(borrowed, Cow::Borrowed(_)),
        matches!(owned, Cow::Owned(_))
    );

    let cell: Cell<u8> = made(1u8);
    let refcell: RefCell<u8> = made(2u8);
    let mutex: Mutex<u8> = made(3u8);
    let option: Option<u8> = made(4u8);
    let counted: Rc<u8> = made(5u8);
    let lent: Option<&u8> = made(&Some(6u8));
    let mut held = Some(7u8);
    let lent_mutably: Option<&mut u8> = made(&mut held);
    if let Some(value) = lent_mutably {
        *value += 1;
    }
    println!(
        "{} {} {:?} {option:?} {counted} {lent:?} {held:?}",
        cell.get(),
        refcell.borrow(),
        mutex.lock().map(|value| *value).unwrap_or_default()
    );

    let array: Result<[u8; 2], Vec<u8>> = tried(vec![1u8, 2]);
    let wrong: Result<[u8; 3], Vec<u8>> = tried(vec![1u8, 2]);
    let copied: Result<[u8; 2], _> = tried(&[3u8, 4][..]);
    let short: Result<[u8; 2], _> = <[u8; 2]>::try_from(&[5u8][..]);
    let reference: Result<&[u8; 1], _> = tried(&[6u8][..]);
    let boxed_array: Result<Box<[u8; 2]>, Box<[u8]>> = tried(vec![7u8, 8].into_boxed_slice());
    let boxed_of_vec: Result<Box<[u8; 1]>, Vec<u8>> = <Box<[u8; 1]>>::try_from(vec![9u8, 10]);
    println!("{array:?} {wrong:?} {copied:?} {reference:?} {boxed_array:?} {boxed_of_vec:?}");
    match short {
        Ok(array) => println!("{array:?}"),
        Err(error) => println!("{error} / {error:?}"),
    }
}
