//! Covers: fixtures::std_sources, fixtures::collect_fallible.
//! Where iterators come from and what collecting into `Option` and `Result` leaves: `once`,
//! `empty`, `from_fn`, `successors`, `cycle` and `repeat`; `next_if`, `try_for_each`, `try_fold`;
//! entries made from their keys; `clone_from` of values, collections, a cell and a type whose
//! own `clone_from` differs from `clone`; a pin written through; integers from chars; collecting
//! into every collection through `Option` and `Result`, which builds from the items before the
//! one that stops it, drops the rest and then what it built, and keeps the last of equal keys of
//! a tree; a string so gathered from each kind of text item; and `ready`, polled, unpolled and
//! polled twice.

use crate::kit::Tick;
use std::borrow::Cow;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::future::{Future, ready};
use std::iter;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

#[derive(Copy, Debug)]
struct CloneCounter(u8);

#[expect(
    clippy::non_canonical_clone_impl,
    reason = "`clone_from` reached through a bound differs from `clone`"
)]
impl Clone for CloneCounter {
    fn clone(&self) -> Self {
        *self
    }

    fn clone_from(&mut self, source: &Self) {
        self.0 = source.0.wrapping_add(1);
    }
}

fn clone_into<T: Copy + Clone>(target: &mut T, source: &T) {
    target.clone_from(source);
}

fn integer_from_char<T: TryFrom<char>>(value: char) -> Result<T, T::Error> {
    T::try_from(value)
}

fn sources() {
    let once: Vec<i32> = iter::once(1)
        .chain(iter::empty())
        .chain(iter::once(2))
        .collect();
    let mut count = 0;
    let generated: Vec<i32> = iter::from_fn(|| {
        count += 1;
        (count < 4).then_some(count * count)
    })
    .collect();
    let powers: Vec<u32> = iter::successors(Some(1_u32), |value| value.checked_mul(10))
        .take(5)
        .collect();
    println!(
        "{once:?} {generated:?} {powers:?} {:?} {:?}",
        "ab".chars().cycle().take(5).collect::<String>(),
        iter::repeat("x").skip(1).take(3).collect::<Vec<_>>()
    );
    let mut peekable = [1, 2, 3, 10, 11].into_iter().peekable();
    let mut small = Vec::new();
    while let Some(value) = peekable.next_if(|value| *value < 5) {
        small.push(value);
    }
    println!(
        "{small:?} {:?} {:?}",
        peekable.next_if_eq(&10),
        peekable.next_if_eq(&99)
    );
    let stopped = [1, 2, 3, 4]
        .iter()
        .try_for_each(|value| if *value < 3 { Ok(()) } else { Err(*value) });
    println!(
        "{stopped:?} {:?} {}",
        [1, 2, 3]
            .iter()
            .try_fold(0_i32, |sum, value| sum.checked_add(*value)),
        [3, 1].iter().is_sorted()
    );
    let mut scores: HashMap<String, usize> = HashMap::new();
    let mut ordered: BTreeMap<&str, usize> = BTreeMap::new();
    println!(
        "{} {} {}",
        scores
            .entry("alpha".to_owned())
            .or_insert_with_key(|key| key.len()),
        ordered.entry("b").or_insert_with_key(|key| key.len()),
        std::convert::identity(5)
    );
    let borrowed: Result<&i32, String> = Ok(&4);
    let mut label = String::from("first");
    label.clone_from(&String::from("second"));
    let mut number = 3;
    number.clone_from(&8);
    let mut counted = CloneCounter(1);
    clone_into(&mut counted, &CloneCounter(2));
    println!("{:?} {label} {number} {counted:?}", borrowed.copied());
    let mut deque = VecDeque::with_capacity(16);
    deque.extend([1, 2, 3]);
    deque.clone_from(&VecDeque::from([7, 8]));
    let mut heap = BinaryHeap::with_capacity(16);
    heap.extend([1, 2, 3]);
    heap.clone_from(&BinaryHeap::from([7, 8]));
    let mut cell = RefCell::new(CloneCounter(1));
    cell.clone_from(&RefCell::new(CloneCounter(4)));
    println!(
        "{} {deque:?} {} {:?} {:?}",
        deque.capacity(),
        heap.capacity(),
        heap.into_sorted_vec(),
        cell.into_inner()
    );
    let mut pinned_value = 5;
    let mut pinned = Pin::new(&mut pinned_value);
    *pinned += 1;
    *pinned.as_mut().get_mut() += 1;
    let short: Result<u16, _> = integer_from_char('⚧');
    let wide: Result<u16, _> = integer_from_char('🥷');
    println!(
        "{} {:?} {} {:?} {}",
        *pinned,
        u8::try_from('ÿ').ok(),
        u8::try_from('Ā').is_err(),
        short.ok(),
        wide.is_err()
    );
}

/// A key that says when it is compared.
#[derive(Debug)]
struct Keyed(u32);

impl PartialEq for Keyed {
    fn eq(&self, other: &Self) -> bool {
        println!("eq {} {}", self.0, other.0);
        self.0 == other.0
    }
}

impl Eq for Keyed {}

impl PartialOrd for Keyed {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Keyed {
    fn cmp(&self, other: &Self) -> Ordering {
        println!("cmp {} {}", self.0, other.0);
        self.0.cmp(&other.0)
    }
}

fn items(stop: u8) -> impl Iterator<Item = Option<(u32, Tick)>> {
    [5, 2, 7, 2, 9, 4]
        .into_iter()
        .zip(0..)
        .map(move |(key, value)| (value != stop).then(|| (key, Tick(value))))
}

fn collected() {
    let found: Option<BTreeMap<u32, Tick>> = items(9).collect();
    println!("{found:?}");
    drop(found);
    let stopped: Option<BTreeMap<u32, Tick>> = items(4).collect();
    let hashed: Option<HashMap<u32, Tick>> = items(1).collect();
    println!("{stopped:?} {}", hashed.is_none());
    let set: Option<BTreeSet<u32>> = [Some(3), Some(1), Some(3)].into_iter().collect();
    let hash_set: Option<HashSet<u32>> = [Some(3), None].into_iter().collect();
    let deque: Option<VecDeque<Tick>> =
        [Some(Tick(10)), None, Some(Tick(11))].into_iter().collect();
    let heap: Option<BinaryHeap<u32>> = [Some(4), Some(9), Some(1)].into_iter().collect();
    println!(
        "{set:?} {hash_set:?} {deque:?} {:?}",
        heap.map(BinaryHeap::into_sorted_vec)
    );
    let tree_set: Result<BTreeSet<u32>, String> =
        [Ok(2), Err("two".to_owned()), Ok(1)].into_iter().collect();
    let vector: Result<Vec<Tick>, String> = [Ok(Tick(20)), Ok(Tick(21)), Err("stop".to_owned())]
        .into_iter()
        .collect();
    println!("{tree_set:?} {vector:?}");
    let text: Option<String> = ["ab", "cd"].into_iter().map(Some).collect();
    let chars: Result<String, u8> = [Ok('x'), Err(3), Ok('y')].into_iter().collect();
    let unit: Option<()> = [Some(()), None, Some(())].into_iter().collect();
    let checked: Result<(), String> = [Ok(()), Err("no".to_owned()), Ok(())].into_iter().collect();
    println!("{text:?} {chars:?} {unit:?} {checked:?}");
    let tree: BTreeMap<Keyed, u32> = [(Keyed(3), 0), (Keyed(1), 1), (Keyed(3), 2), (Keyed(2), 3)]
        .into_iter()
        .collect();
    println!("{tree:?}");
    let tree = BTreeMap::from([(Keyed(8), 'a'), (Keyed(8), 'b')]);
    println!("{tree:?}");
    let set: BTreeSet<Keyed> = [Keyed(4), Keyed(1), Keyed(4)].into_iter().collect();
    println!("{set:?}");
    let mut future = pin!(ready(Tick(30)));
    let polled = future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()));
    println!("{} {}", polled.is_ready(), polled.is_pending());
    drop(polled);
    drop(ready(Tick(31)));
    texts_collected();
}

/// Text gathered into `Option<String>` and `Result<String, E>` from characters, borrowed
/// characters, borrowed and boxed text, strings and cows of text: what the items before the one
/// that stops it make, which items were taken, and the room of the string a cow first makes.
fn texts_collected() {
    let chars: Option<String> = [Some('a'), None, Some('b')]
        .into_iter()
        .inspect(|item| println!("char {item:?}"))
        .collect();
    let lent: Option<String> = ['a', 'b'].iter().map(Some).collect();
    let strs: Option<String> = [Some("ab"), None, Some("cd")]
        .into_iter()
        .inspect(|item| println!("str {item:?}"))
        .collect();
    let all_strs: Result<String, u8> = [Ok("ab"), Ok("cd")].into_iter().collect();
    println!("{chars:?} {lent:?} {strs:?} {all_strs:?}");
    let strings: Result<String, u8> = [Ok(String::from("ab")), Err(1), Ok(String::from("cd"))]
        .into_iter()
        .inspect(|item| println!("string {item:?}"))
        .collect();
    let all_strings: Option<String> = [Some(String::from("ab")), Some(String::from("cd"))]
        .into_iter()
        .collect();
    let boxes: Result<String, u8> = [Ok(Box::<str>::from("ab")), Err(2), Ok(Box::from("cd"))]
        .into_iter()
        .inspect(|item| println!("box {item:?}"))
        .collect();
    let all_boxes: Option<String> = [Some(Box::<str>::from("ab")), Some(Box::from("cd"))]
        .into_iter()
        .collect();
    println!("{strings:?} {all_strings:?} {boxes:?} {all_boxes:?}");
    let cows: Option<String> = [Some(Cow::Borrowed("ab")), None, Some(Cow::Borrowed("cd"))]
        .into_iter()
        .inspect(|item| println!("cow {item:?}"))
        .collect();
    let all_cows: Option<String> = [Some(Cow::Borrowed("ab")), Some(Cow::Owned("cd".to_owned()))]
        .into_iter()
        .collect();
    let cow_results: Result<String, u8> =
        [Ok(Cow::Borrowed("ab")), Err(3), Ok(Cow::Borrowed("cd"))]
            .into_iter()
            .inspect(|item| println!("cow result {item:?}"))
            .collect();
    let all_cow_results: Result<String, u8> = [Ok(Cow::Borrowed("ab")), Ok(Cow::Borrowed("cd"))]
        .into_iter()
        .collect();
    println!("{cows:?} {all_cows:?} {cow_results:?} {all_cow_results:?}");
    let borrowed: Option<String> = [Some(Cow::Borrowed("abc"))].into_iter().collect();
    let mut spare = String::with_capacity(16);
    spare.push_str("ab");
    let owned: Result<String, u8> = [Ok(Cow::<str>::Owned(spare))].into_iter().collect();
    println!(
        "room {:?} {:?}",
        borrowed.as_ref().map(String::capacity),
        owned.as_ref().map(String::capacity)
    );
}

pub fn main() {
    sources();
    collected();
}

pub async fn panic_case_ready_polled_twice() {
    println!("{}", ready(4).await + ready(5).await);
    let mut future = pin!(ready(1));
    let mut context = Context::from_waker(Waker::noop());
    println!(
        "{}",
        matches!(future.as_mut().poll(&mut context), Poll::Ready(1))
    );
    let _ = future.as_mut().poll(&mut context);
}
