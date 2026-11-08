//! Covers: fixtures::std_bounds_more.
//! Standard traits whose methods generic code calls through the record its bound hands it, by an
//! impl of the standard library's and of the crate's: `Deref` and `DerefMut` (a box, a `&mut`, a
//! `RefMut`, a crate type), `Index` and `IndexMut` (vectors, arrays, slices, deques, text, maps),
//! `TryFrom` and `TryInto`, `From` and array `Clone`, `FromIterator` (into options, partitions
//! and unzips of the crate's), and `Error` sources chained through boxes, `Arc` and objects.

use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::convert::AsRef;
use std::error::Error;
use std::fmt::{self, Debug, Display};
use std::ops::{Deref, DerefMut, Index, IndexMut, Range};
use std::sync::Arc;

struct Shown<T: Display>(T);

impl<T: Display> Deref for Shown<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

struct Counter {
    hits: Vec<u32>,
}

impl Deref for Counter {
    type Target = Vec<u32>;

    fn deref(&self) -> &Vec<u32> {
        &self.hits
    }
}

impl DerefMut for Counter {
    fn deref_mut(&mut self) -> &mut Vec<u32> {
        &mut self.hits
    }
}

fn shown<T: Debug>(value: &T) -> String {
    format!("{value:?}")
}

fn first_of<T: Deref<Target = [u8]>>(value: &T) -> Option<u8> {
    value.first().copied()
}

fn doubled<T: Deref<Target = u8>>(value: Option<T>) -> Option<u8> {
    value.as_deref().map(|byte| byte * 2)
}

fn bump<T: DerefMut<Target = Vec<u32>>>(target: &mut T) -> usize {
    target.push(7);
    target.len()
}

fn touch_deref<T: DerefMut>(target: &mut T) {
    let _: &mut T::Target = &mut *target;
}

fn set<T: DerefMut<Target = i32>>(target: &mut T, value: i32) {
    **target = value;
}

fn dereferenced<T: DerefMut<Target = i32>>(target: &mut T) -> i32 {
    *DerefMut::deref_mut(target)
}

fn zeroed<C: IndexMut<usize, Output = i32>>(values: &mut C, at: usize) {
    values[at] = 0;
}

fn appended<C: IndexMut<usize, Output = Vec<i32>>>(values: &mut C, at: usize) {
    values[at].push(4);
}

fn touch_index<C: IndexMut<usize>>(values: &mut C, at: usize) {
    let _: &mut C::Output = &mut values[at];
}

fn middle<C: ?Sized + Index<Range<usize>, Output = [i32]>>(values: &C) -> &[i32] {
    &values[1..3]
}

fn replace_middle<C: ?Sized + IndexMut<Range<usize>, Output = [i32]>>(values: &mut C) {
    values[1..3][0] = 8;
}

fn text_middle<C: ?Sized + Index<Range<usize>, Output = str>>(value: &C) -> &str {
    &value[1..3]
}

fn touch_text_middle<C: ?Sized + IndexMut<Range<usize>, Output = str>>(value: &mut C) {
    let _: &mut str = &mut value[1..3];
}

fn map_value<'a, C: Index<&'static str, Output = u8>>(values: &'a C, key: &'static str) -> &'a u8 {
    &values[key]
}

fn narrowed<T: TryFrom<i64>>(value: i64) -> Result<T, T::Error> {
    T::try_from(value)
}

fn widened<T: TryInto<u8>>(value: T) -> Option<u8> {
    value.try_into().ok()
}

fn converted<Source, Target: From<Source>>(value: Source) -> Target {
    Target::from(value)
}

fn duplicated<T: Clone>(value: &T) -> T {
    value.clone()
}

fn gathered<C: FromIterator<u8>>(count: u8) -> C {
    (1..=count).collect()
}

fn built<C: FromIterator<u8>>(values: Vec<u8>) -> C {
    C::from_iter(values)
}

fn optional<C: FromIterator<Option<u8>>>(values: Vec<Option<u8>>) -> C {
    values.into_iter().collect()
}

fn paired<C: FromIterator<(u8, char)>>() -> C {
    [(2, 'b'), (1, 'a'), (2, 'c')].into_iter().collect()
}

#[derive(Debug, Default)]
struct Tally {
    total: u32,
    seen: usize,
}

impl FromIterator<u8> for Tally {
    fn from_iter<I: IntoIterator<Item = u8>>(iterable: I) -> Self {
        let mut tally = Tally::default();
        tally.extend(iterable);
        tally
    }
}

impl Extend<u8> for Tally {
    fn extend<I: IntoIterator<Item = u8>>(&mut self, iterable: I) {
        for value in iterable {
            self.total += u32::from(value);
            self.seen += 1;
        }
    }
}

#[derive(Debug, Default)]
struct Letters(String);

impl Extend<char> for Letters {
    fn extend<I: IntoIterator<Item = char>>(&mut self, iterable: I) {
        for character in iterable {
            self.0.push(character);
        }
    }
}

#[derive(Debug)]
struct Failure {
    code: u8,
    cause: Option<Box<Failure>>,
}

impl Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "failure {}", self.code)
    }
}

impl Error for Failure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.cause
            .as_deref()
            .map(|cause| cause as &(dyn Error + 'static))
    }
}

fn failure(code: u8, cause: u8) -> Failure {
    Failure {
        code,
        cause: Some(Box::new(Failure {
            code: cause,
            cause: None,
        })),
    }
}

fn chain<E: Error>(error: &E) -> Vec<String> {
    let mut messages = vec![error.to_string()];
    let mut current = error.source();
    while let Some(next) = current {
        messages.push(next.to_string());
        current = next.source();
    }
    messages
}

#[derive(Debug)]
struct Plain;

impl Display for Plain {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("plain")
    }
}

impl Error for Plain {}

fn depth(error: &dyn Error) -> usize {
    let mut depth = 0;
    let mut current = Some(error);
    while let Some(next) = current {
        depth += 1;
        current = next.source();
    }
    depth
}

fn derefs() {
    println!(
        "{} {} {}",
        shown(&DefaultHasher::new()),
        shown(&'ß'.to_uppercase()),
        shown(&'İ'.to_lowercase())
    );
    println!(
        "{:?} {:?}",
        first_of(&vec![4u8, 5]),
        first_of(&String::from("hi").into_bytes())
    );
    println!(
        "{:?} {:?} {:?}",
        doubled(Some(Box::new(4u8))),
        doubled(None::<Box<u8>>),
        Some(Shown(3u8)).as_deref().copied()
    );
    let mut counter = Counter { hits: vec![1, 2] };
    touch_deref(&mut counter);
    println!("{} {:?}", bump(&mut counter), counter.hits);
    let mut boxed_values = Box::new(vec![1u32, 2]);
    println!("{} {boxed_values:?}", bump(&mut boxed_values));
    let mut boxed_number = Box::new(4);
    set(&mut boxed_number, 5);
    let mut referred_number = 6;
    let mut reference = &mut referred_number;
    set(&mut reference, 7);
    let guarded_number = RefCell::new(6);
    {
        let mut guard = guarded_number.borrow_mut();
        set(&mut guard, 8);
    }
    println!(
        "{boxed_number} {referred_number} {}",
        guarded_number.into_inner()
    );
    *DerefMut::deref_mut(&mut boxed_number) = 6;
    println!(
        "{} {}",
        dereferenced(&mut boxed_number),
        AsRef::<str>::as_ref(&String::from("view"))
    );
}

fn indexes() {
    let mut values = vec![1, 2, 3];
    touch_index(&mut values, 0);
    zeroed(&mut values, 1);
    let mut nested = vec![vec![1, 2], vec![3]];
    appended(&mut nested, 1);
    let mut array = [5, 6, 7];
    touch_index(&mut array, 0);
    zeroed(&mut array, 1);
    replace_middle(&mut array);
    let mut sliced = [1, 2, 3, 4];
    replace_middle(&mut sliced[..]);
    let mut deque = VecDeque::from([1, 2, 3]);
    let before = deque[1];
    zeroed(&mut deque, 1);
    println!(
        "{values:?} {nested:?} {array:?} {:?} {:?} {before} {}",
        middle(&array),
        middle(&sliced[..]),
        deque[1]
    );
    let mut text = String::from("abcd");
    touch_text_middle(&mut text);
    println!("{}", text_middle(&text));
    let borrowed = text.as_mut_str();
    touch_text_middle(borrowed);
    println!("{}", text_middle(borrowed));
    *IndexMut::index_mut(&mut values, 0) = 4;
    println!("{} {values:?}", Index::index(&values, 2));
    let hashed = HashMap::from([(String::from("one"), 1u8)]);
    let ordered = BTreeMap::from([(String::from("two"), 2u8)]);
    println!(
        "{} {}",
        map_value(&hashed, "one"),
        map_value(&ordered, "two")
    );
}

fn conversions() {
    println!(
        "{:?} {:?} {:?}",
        narrowed::<u8>(200),
        narrowed::<u8>(300).is_err(),
        narrowed::<i16>(-5)
    );
    println!("{:?} {:?}", widened(250u32), widened(-1i32));
    let text: String = converted('é');
    let mut allocated = String::with_capacity(20);
    allocated.push_str("abc");
    let bytes: Vec<u8> = converted(allocated);
    let boxed_text: Box<str> = converted("box");
    let boxed_value: Box<u16> = converted(9_u16);
    println!(
        "{text} {bytes:?} {} {} {boxed_value}",
        bytes.capacity(),
        &*boxed_text
    );
    println!(
        "{:?}",
        duplicated(&[String::from("left"), String::from("right")])
    );
    let listed: Vec<u8> = gathered(4);
    let ordered: BTreeSet<u8> = gathered(3);
    let mut hashed: Vec<u8> = gathered::<HashSet<u8>>(5).into_iter().collect();
    hashed.sort();
    let queued: VecDeque<u8> = built(vec![9, 8]);
    let whole: Option<Vec<u8>> = optional(vec![Some(1), Some(2)]);
    let broken: Option<BTreeSet<u8>> = optional(vec![Some(1), None]);
    println!("{listed:?} {ordered:?} {hashed:?} {queued:?} {whole:?} {broken:?}");
    let tally: Tally = gathered(4);
    let direct = Tally::from_iter(vec![5, 6]);
    let collected: Tally = vec![1u8, 1].into_iter().collect();
    let through: Tally = built(vec![3, 4, 5]);
    let (small, large): (Tally, Tally) = (1..=5).partition(|value| *value < 3);
    let (numbers, letters): (Tally, Letters) = [(1u8, 'a'), (2, 'b'), (3, 'c')].into_iter().unzip();
    let map: BTreeMap<u8, char> = paired();
    println!(
        "{tally:?} {direct:?} {collected:?} {through:?} {small:?} {large:?} {numbers:?} {letters:?} {map:?}"
    );
}

fn errors() {
    let chained = failure(2, 1);
    println!(
        "{:?} {:?} {:?}",
        chain(&chained),
        chain(&Plain),
        chained.source().map(ToString::to_string)
    );
    println!("{} {}", depth(&chained), depth(&Plain));
    let boxed_source = Box::new(failure(4, 3));
    println!(
        "forwarded {:?}",
        <Box<Failure> as Error>::source(&boxed_source).map(ToString::to_string)
    );
    let shared_source: Arc<dyn Error> = Arc::new(failure(6, 5));
    println!(
        "shared {:?}",
        <Arc<dyn Error> as Error>::source(&shared_source).map(ToString::to_string)
    );
    let Err(parsed) = "x".parse::<u8>() else {
        return;
    };
    println!("{:?} {}", chain(&parsed), parsed.source().is_none());
    let error: &dyn Error = &parsed;
    let debug: &dyn Debug = error;
    let display: &dyn Display = error;
    println!("{debug:?} {display}");
    if let Err(owned) = "x".parse::<u8>() {
        let owned_error: Box<dyn Error> = Box::new(owned);
        let owned_debug: Box<dyn Debug> = owned_error;
        println!("{owned_debug:?}");
    }
    println!(
        "{:?} {:?}",
        chain(&Box::new(Plain)),
        chain(&Arc::new(&chained))
    );
    let boxed: Box<dyn Error> = Box::new(chained);
    let counted: Arc<dyn Error> = Arc::new(Plain);
    let text: Box<dyn Error> = "broken".into();
    println!(
        "{} {} {:?} {} {}",
        depth(boxed.as_ref()),
        boxed.source().is_some(),
        chain(&counted),
        depth(text.as_ref()),
        text.source().is_none()
    );
}

pub fn main() {
    derefs();
    indexes();
    conversions();
    errors();
}
