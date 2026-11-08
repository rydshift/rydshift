//! Bounds by standard traits whose methods generic code calls through the record its bound
//! hands it: `Deref` and `DerefMut`, `IndexMut`, `TryFrom` and `TryInto`, `FromIterator` and
//! `Error`, `From` and array `Clone`, each by an impl of the standard library's and of the
//! crate's.

use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
use std::convert::AsRef;
use std::error::Error;
use std::fmt::{self, Debug, Display};
use std::ops::{Deref, DerefMut, Index, IndexMut, Range};
use std::sync::Arc;

struct Shown<T: Display>(T);

fn shown<T: Debug>(value: &T) -> String {
    format!("{value:?}")
}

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

fn deque_indexed() -> (i32, i32) {
    let mut values = VecDeque::from([1, 2, 3]);
    let before = values[1];
    zeroed(&mut values, 1);
    (before, values[1])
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

fn map_value<'a, C: Index<&'static str, Output = u8>>(
    values: &'a C,
    key: &'static str,
) -> &'a u8 {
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
        for value in iterable {
            tally.total += u32::from(value);
            tally.seen += 1;
        }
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

pub fn main() {
    println!("{}", shown(&DefaultHasher::new()));
    println!("{}", shown(&'ß'.to_uppercase()));
    println!("{}", shown(&'İ'.to_lowercase()));
    println!(
        "{:?} {:?}",
        first_of(&vec![4u8, 5]),
        first_of(&String::from("hi").into_bytes())
    );
    println!(
        "{:?} {:?}",
        doubled(Some(Box::new(4u8))),
        doubled(None::<Box<u8>>)
    );
    println!("{:?}", Some(Shown(3u8)).as_deref().copied());
    let mut counter = Counter { hits: vec![1, 2] };
    touch_deref(&mut counter);
    println!("{} {:?}", bump(&mut counter), counter.hits);
    let mut boxed_values = Box::new(vec![1u32, 2]);
    println!("{} {:?}", bump(&mut boxed_values), boxed_values);
    let mut boxed_number = Box::new(4);
    set(&mut boxed_number, 5);
    println!("{boxed_number}");
    let mut referred_number = 6;
    let mut reference = &mut referred_number;
    set(&mut reference, 7);
    println!("{referred_number}");
    let guarded_number = RefCell::new(6);
    {
        let mut guard = guarded_number.borrow_mut();
        set(&mut guard, 8);
    }
    println!("{}", guarded_number.into_inner());
    let mut values = vec![1, 2, 3];
    touch_index(&mut values, 0);
    zeroed(&mut values, 1);
    println!("{values:?}");
    let mut nested = vec![vec![1, 2], vec![3]];
    appended(&mut nested, 1);
    println!("{nested:?}");
    let mut array = [5, 6, 7];
    touch_index(&mut array, 0);
    zeroed(&mut array, 1);
    println!("{array:?}");
    replace_middle(&mut array);
    println!("{:?}", middle(&array));
    let mut sliced = [1, 2, 3, 4];
    replace_middle(&mut sliced[..]);
    println!("{:?}", middle(&sliced[..]));
    println!("{:?}", deque_indexed());
    let mut text = String::from("abcd");
    touch_text_middle(&mut text);
    println!("{}", text_middle(&text));
    let borrowed = text.as_mut_str();
    touch_text_middle(borrowed);
    println!("{}", text_middle(borrowed));
    println!("{}", Index::index(&values, 2));
    *IndexMut::index_mut(&mut values, 0) = 4;
    let mut boxed_number = Box::new(5i32);
    *DerefMut::deref_mut(&mut boxed_number) = 6;
    println!(
        "{} {}",
        dereferenced(&mut boxed_number),
        AsRef::<str>::as_ref(&String::from("view"))
    );
    let mut boxed_values = Box::new(vec![1u32]);
    println!("{}", bump(&mut boxed_values));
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
    println!("{text} {bytes:?} {} {}", bytes.capacity(), &*boxed_text);
    println!("{boxed_value}");
    println!(
        "{:?}",
        duplicated(&[String::from("left"), String::from("right")])
    );
    let listed: Vec<u8> = gathered(4);
    let ordered: BTreeSet<u8> = gathered(3);
    let mut hashed: Vec<u8> = gathered::<HashSet<u8>>(5).into_iter().collect();
    hashed.sort();
    let queued: VecDeque<u8> = built(vec![9, 8]);
    println!("{listed:?} {ordered:?} {hashed:?} {queued:?}");
    let whole: Option<Vec<u8>> = optional(vec![Some(1), Some(2)]);
    let broken: Option<BTreeSet<u8>> = optional(vec![Some(1), None]);
    println!("{whole:?} {broken:?}");
    let tally: Tally = gathered(4);
    let direct = Tally::from_iter(vec![5, 6]);
    let collected: Tally = vec![1u8, 1].into_iter().collect();
    let through: Tally = built(vec![3, 4, 5]);
    println!("{tally:?} {direct:?} {collected:?} {through:?}");
    let (small, large): (Tally, Tally) = (1..=5).partition(|value| *value < 3);
    println!("{small:?} {large:?}");
    let (numbers, letters): (Tally, Letters) = [(1u8, 'a'), (2, 'b'), (3, 'c')].into_iter().unzip();
    println!("{numbers:?} {letters:?}");
    let map: BTreeMap<u8, char> = paired();
    println!("{map:?}");
    let hashed = std::collections::HashMap::from([(String::from("one"), 1u8)]);
    let ordered = BTreeMap::from([(String::from("two"), 2u8)]);
    println!(
        "{} {}",
        map_value(&hashed, "one"),
        map_value(&ordered, "two")
    );
    let failure = Failure {
        code: 2,
        cause: Some(Box::new(Failure {
            code: 1,
            cause: None,
        })),
    };
    println!("{:?} {:?}", chain(&failure), chain(&Plain));
    println!("{:?}", failure.source().map(ToString::to_string));
    println!("{} {}", depth(&failure), depth(&Plain));
    let boxed_source = Box::new(Failure {
        code: 4,
        cause: Some(Box::new(Failure {
            code: 3,
            cause: None,
        })),
    });
    println!(
        "forwarded {:?}",
        <Box<Failure> as Error>::source(&boxed_source).map(ToString::to_string)
    );
    let shared_source: Arc<dyn Error> = Arc::new(Failure {
        code: 6,
        cause: Some(Box::new(Failure {
            code: 5,
            cause: None,
        })),
    });
    println!(
        "shared {:?}",
        <Arc<dyn Error> as Error>::source(&shared_source).map(ToString::to_string)
    );
    let parsed = "x".parse::<u8>().unwrap_err();
    println!("{:?} {}", chain(&parsed), parsed.source().is_none());
    let error: &dyn Error = &parsed;
    let debug: &dyn Debug = error;
    let display: &dyn Display = error;
    println!("{debug:?} {display}");
    let owned_error: Box<dyn Error> = Box::new("x".parse::<u8>().unwrap_err());
    let owned_debug: Box<dyn Debug> = owned_error;
    println!("{owned_debug:?}");
    println!(
        "{:?} {:?}",
        chain(&Box::new(Plain)),
        chain(&Arc::new(&failure))
    );
    let boxed: Box<dyn Error> = Box::new(failure);
    println!("{} {}", depth(boxed.as_ref()), boxed.source().is_some());
    let counted: Arc<dyn Error> = Arc::new(Plain);
    println!("{:?}", chain(&counted));
    let text: Box<dyn Error> = "broken".into();
    println!("{} {}", depth(text.as_ref()), text.source().is_none());
}
