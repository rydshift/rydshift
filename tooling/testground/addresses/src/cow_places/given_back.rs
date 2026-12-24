//! What generic code gives back of a `Cow` of the array that the bound reaches: inside holders
//! of the crate's and the standard library's, guards, slices, iterators, entries, readers,
//! wrappers, a function and a trait object, each lending where the array's elements lie.

use std::borrow::Cow;
use std::cell::{Ref, RefCell};
use std::collections::binary_heap::PeekMut;
use std::collections::btree_map::Entry as TreeEntry;
use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, BinaryHeap, HashMap, VecDeque};
use std::fmt::Debug;
use std::io::{self, Cursor, Read, Take};
use std::iter::Peekable;
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::num::Wrapping;
use std::ops::{Range, RangeInclusive};
use std::rc::Rc;
use std::sync::{PoisonError, RwLock, RwLockReadGuard};
use std::vec::IntoIter;

use super::{Lent, address, offset};

/// A value of a type parameter held in a struct of the crate's.
struct Holding<Held> {
    held: Held,
    count: usize,
}

/// Values of the bound given back inside an option, a vector, a tuple and a struct.
fn nested<Lending: Lent>(
    first: Lending,
    second: Lending,
    third: Lending,
) -> (Option<Lending>, Vec<Lending>, Holding<Lending>) {
    (
        Some(first),
        vec![second],
        Holding {
            held: third,
            count: 1,
        },
    )
}

/// Values of the bound given back behind shared references, inside an option and a tuple.
fn referenced<'held, Lending: Lent>(
    first: &'held Lending,
    second: &'held Lending,
) -> (Option<&'held Lending>, (&'held Lending, u8)) {
    (Some(first), (second, 2))
}

/// Values of a type parameter held in holders of the standard library's.
struct Holders<Held> {
    boxed: Box<Held>,
    shared: Rc<Held>,
    hashed: HashMap<u8, Held>,
    ordered: BTreeMap<u8, Held>,
    queued: VecDeque<Held>,
    celled: RefCell<Held>,
}

/// Values of the bound given back inside holders of the standard library's.
fn held<Lending: Lent>(
    boxed: Lending,
    shared: Lending,
    hashed: Lending,
    ordered: Lending,
    queued: Lending,
    celled: Lending,
) -> Holders<Lending> {
    Holders {
        boxed: Box::new(boxed),
        shared: Rc::new(shared),
        hashed: HashMap::from([(1, hashed)]),
        ordered: BTreeMap::from([(1, ordered)]),
        queued: VecDeque::from([queued]),
        celled: RefCell::new(celled),
    }
}

/// A value of a type parameter held by a struct with a destructor of its own, which runs once, and
/// a marker of it, which holds none.
struct Guarded<Held> {
    held: Held,
    marker: PhantomData<Held>,
}

impl<Held> Drop for Guarded<Held> {
    fn drop(&mut self) {
        println!("guard dropped");
    }
}

/// A value of the bound given back inside a struct with a destructor.
fn guarded<Lending: Lent>(lending: Lending) -> Guarded<Lending> {
    Guarded {
        held: lending,
        marker: PhantomData,
    }
}

/// Values of a type parameter held by a struct that holds itself, through a box and a vector.
struct Chain<Held> {
    held: Held,
    next: Option<Box<Chain<Held>>>,
    branches: Vec<Chain<Held>>,
}

/// Values of the bound given back inside a struct that holds itself.
fn chained<Lending: Lent>(first: Lending, second: Lending, third: Lending) -> Chain<Lending> {
    Chain {
        held: first,
        next: Some(Box::new(Chain {
            held: second,
            next: None,
            branches: Vec::new(),
        })),
        branches: vec![Chain {
            held: third,
            next: None,
            branches: Vec::new(),
        }],
    }
}

/// A value of the bound given back behind a `&mut` of where it was put.
fn changed<'held, Lending: Lent + 'held>(lending: Lending) -> &'held mut Lending {
    Box::leak(Box::new(lending))
}

/// Values of the bound given back in a shared slice and a mutable one.
fn sliced<'held, Lending: Lent + 'held>(
    first: Lending,
    second: Lending,
    third: Lending,
) -> (&'held [Lending], &'held mut [Lending]) {
    (Vec::leak(vec![first]), Vec::leak(vec![second, third]))
}

/// A value of the bound given back behind a raw pointer to where it was put.
fn pointed<Lending: Lent>(lending: Lending) -> *mut Lending {
    Box::into_raw(Box::new(lending))
}

/// Values of a type parameter held by an enum that holds itself at its arguments swapped.
enum Swap<First, Second> {
    Ends(First),
    Turned(Box<Swap<Second, First>>),
}

impl<First, Second> Swap<First, Second> {
    fn first(&self) -> Option<&First> {
        match self {
            Self::Ends(first) => Some(first),
            Self::Turned(turned) => turned.second(),
        }
    }

    fn second(&self) -> Option<&Second> {
        match self {
            Self::Ends(_) => None,
            Self::Turned(turned) => turned.first(),
        }
    }
}

/// A value of the bound given back two swaps deep.
fn turned<Lending: Lent>(lending: Lending) -> Swap<Lending, u8> {
    Swap::Turned(Box::new(Swap::Turned(Box::new(Swap::Ends(lending)))))
}

/// Values of the bound given back inside guards that read them where they lie.
fn reads<'held, Lending: Lent + Ord + 'held>(
    celled: Lending,
    locked: Lending,
    heaped: [Lending; 2],
) -> (
    Ref<'held, Lending>,
    RwLockReadGuard<'held, Lending>,
    Option<PeekMut<'held, Lending>>,
) {
    let cell: &'held RefCell<Lending> = Box::leak(Box::new(RefCell::new(celled)));
    let lock: &'held RwLock<Lending> = Box::leak(Box::new(RwLock::new(locked)));
    let heap: &'held mut BinaryHeap<Lending> = Box::leak(Box::new(BinaryHeap::from(heaped)));
    (
        cell.borrow(),
        lock.read().unwrap_or_else(PoisonError::into_inner),
        heap.peek_mut(),
    )
}

/// Values of the bound given back as the ends of ranges.
fn ends_of<Lending: Lent>(
    start: Lending,
    end: Lending,
    low: Lending,
    high: Lending,
) -> (Range<Lending>, RangeInclusive<Lending>) {
    (start..end, low..=high)
}

/// Values of the bound given back as the items of an iterator that peeks.
fn items<Lending: Lent>(first: Lending, second: Lending) -> Peekable<IntoIter<Lending>> {
    vec![first, second].into_iter().peekable()
}

/// Values of the bound given back in the entries of a hash map and a tree map.
fn entered<'held, Lending: Lent + 'held>(
    hashed: Lending,
    ordered: Lending,
) -> (Entry<'held, u8, Lending>, TreeEntry<'held, u8, Lending>) {
    let hash_map: &'held mut HashMap<u8, Lending> =
        Box::leak(Box::new(HashMap::from([(1, hashed)])));
    let tree_map: &'held mut BTreeMap<u8, Lending> =
        Box::leak(Box::new(BTreeMap::from([(1, ordered)])));
    (hash_map.entry(1), tree_map.entry(1))
}

/// A reader of the crate's that holds a value of a type parameter and reads nothing.
struct Silent<Held> {
    held: Held,
}

impl<Held> Read for Silent<Held> {
    fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
        Ok(0)
    }
}

/// Values of the bound given back in a cursor and in the reader a `Take` reads.
fn reading<Lending: Lent>(
    cursored: Lending,
    taken: Lending,
) -> (Cursor<Lending>, Take<Silent<Lending>>) {
    (Cursor::new(cursored), Silent { held: taken }.take(4))
}

/// Values of the bound given back in a `Wrapping` and a `MaybeUninit` written.
fn wrapped<Lending: Lent>(
    wrapping: Lending,
    written: Lending,
) -> (Wrapping<Lending>, MaybeUninit<Lending>) {
    (Wrapping(wrapping), MaybeUninit::new(written))
}

/// A value of the bound given back by each call of a function, a clone of the one it holds.
fn maker<'held, Lending: Lent + Clone + 'held>(
    lending: Lending,
) -> Box<dyn Fn() -> Lending + 'held> {
    Box::new(move || lending.clone())
}

/// What shows a value of a type parameter, by a method with a bound of its own.
trait Shown<Held> {
    fn shown(&self, held: &Held) -> String
    where
        Held: Debug;
}

struct Shower;

impl<Held> Shown<Held> for Shower {
    fn shown(&self, held: &Held) -> String
    where
        Held: Debug,
    {
        format!("shown {held:?}")
    }
}

/// A value of a type parameter held beside a trait object generic over it.
struct Showing<'held, Held> {
    held: Held,
    shower: Box<dyn Shown<Held> + 'held>,
}

/// A value of the bound given back beside a trait object generic over it.
fn showing<'held, Lending: Lent + 'held>(lending: Lending) -> Showing<'held, Lending> {
    Showing {
        held: lending,
        shower: Box::new(Shower),
    }
}

/// Each way generic code gives back a `Cow` of `array`, read where it lends.
pub(super) fn cases(array: &[u32; 3]) {
    let first = address(&array[0]);
    let (some, all, holding) = nested(
        Cow::from(&array[1..]),
        Cow::from(&array[2..]),
        Cow::from(&array[..]),
    );
    println!(
        "{} {} {} {} {some:?} {all:?} {:?}",
        some.as_ref().map_or(0, |cow| address(&**cow) - first),
        all.first().map_or(0, |cow| address(&**cow) - first),
        address(&*holding.held) - first,
        holding.count,
        holding.held,
    );
    let (former, latter) = (Cow::from(&array[1..]), Cow::from(&array[2..]));
    let (maybe, (pair, tag)) = referenced(&former, &latter);
    println!(
        "{} {} {tag} {maybe:?} {pair:?}",
        maybe.map_or(9, |cow| offset(cow, first)),
        offset(pair, first),
    );
    let holders = held(
        Cow::from(&array[..]),
        Cow::from(&array[1..]),
        Cow::from(&array[2..]),
        Cow::from(&array[..2]),
        Cow::from(&array[1..2]),
        Cow::from(&array[2..]),
    );
    println!(
        "{} {} {} {} {} {}",
        offset(&holders.boxed, first),
        offset(&holders.shared, first),
        holders.hashed.get(&1).map_or(9, |cow| offset(cow, first)),
        holders.ordered.get(&1).map_or(9, |cow| offset(cow, first)),
        holders.queued.front().map_or(9, |cow| offset(cow, first)),
        offset(&holders.celled.borrow(), first),
    );
    println!(
        "{:?} {:?} {:?} {:?} {:?} {:?}",
        holders.boxed,
        holders.shared,
        holders.hashed,
        holders.ordered,
        holders.queued,
        holders.celled,
    );
    let guard = guarded(Cow::from(&array[1..]));
    println!(
        "{} {:?} {}",
        offset(&guard.held, first),
        guard.held,
        size_of_val(&guard.marker),
    );
    drop(guard);
    let chain = chained(
        Cow::from(&array[..]),
        Cow::from(&array[1..]),
        Cow::from(&array[2..]),
    );
    println!(
        "{} {} {} {:?}",
        offset(&chain.held, first),
        chain
            .next
            .as_ref()
            .map_or(9, |next| offset(&next.held, first)),
        chain
            .branches
            .first()
            .map_or(9, |branch| offset(&branch.held, first)),
        chain.next.as_ref().map(|next| &next.held),
    );
    let place = changed(Cow::from(&array[1..]));
    println!("{} {place:?}", offset(place, first));
    *place = Cow::from(&array[2..]);
    println!("{} {place:?}", offset(place, first));
    let (shared, unique) = sliced(
        Cow::from(&array[..]),
        Cow::from(&array[1..]),
        Cow::from(&array[2..]),
    );
    unique.swap(0, 1);
    println!(
        "{:?} {:?} {shared:?} {unique:?}",
        shared
            .iter()
            .map(|cow| offset(cow, first))
            .collect::<Vec<_>>(),
        unique
            .iter()
            .map(|cow| offset(cow, first))
            .collect::<Vec<_>>(),
    );
    let pointer = pointed(Cow::from(&array[1..]));
    // SAFETY: `pointed` gives what `Box::into_raw` made, which nothing else holds.
    let unboxed = unsafe { Box::from_raw(pointer) };
    println!("{} {unboxed:?}", offset(&unboxed, first));
    let swapped = turned(Cow::from(&array[1..]));
    println!(
        "{} {:?}",
        swapped.first().map_or(9, |cow| offset(cow, first)),
        swapped.first(),
    );
    let (cell_read, lock_read, peeked) = reads(
        Cow::from(&array[2..]),
        Cow::from(&array[..2]),
        [Cow::from(&array[..]), Cow::from(&array[1..])],
    );
    println!(
        "{} {} {} {cell_read:?} {lock_read:?} {:?}",
        offset(&cell_read, first),
        offset(&lock_read, first),
        peeked.as_ref().map_or(9, |top| offset(top, first)),
        peeked.as_deref(),
    );
    let (range, inclusive) = ends_of(
        Cow::from(&array[..]),
        Cow::from(&array[1..]),
        Cow::from(&array[2..]),
        Cow::from(&array[..2]),
    );
    println!(
        "{} {} {} {} {range:?} {inclusive:?}",
        offset(&range.start, first),
        offset(&range.end, first),
        offset(inclusive.start(), first),
        offset(inclusive.end(), first),
    );
    let mut peekable = items(Cow::from(&array[1..]), Cow::from(&array[2..]));
    let peeked_at = peekable.peek().map_or(9, |cow| offset(cow, first));
    println!(
        "{peeked_at} {:?}",
        peekable.map(|cow| offset(&cow, first)).collect::<Vec<_>>(),
    );
    let (hash_entry, tree_entry) = entered(Cow::from(&array[1..]), Cow::from(&array[2..]));
    let hash_at = match &hash_entry {
        Entry::Occupied(occupied) => offset(occupied.get(), first),
        Entry::Vacant(_) => 9,
    };
    let tree_at = match &tree_entry {
        TreeEntry::Occupied(occupied) => offset(occupied.get(), first),
        TreeEntry::Vacant(_) => 9,
    };
    println!(
        "{hash_at} {tree_at} {:?}",
        hash_entry.or_insert(Cow::from(&array[..])),
    );
    let (cursor, take) = reading(Cow::from(&array[1..]), Cow::from(&array[2..]));
    println!(
        "{} {} {} {:?}",
        offset(cursor.get_ref(), first),
        offset(&take.get_ref().held, first),
        take.limit(),
        cursor.get_ref(),
    );
    let (wrapping, uninit) = wrapped(Cow::from(&array[1..]), Cow::from(&array[2..]));
    // SAFETY: `wrapped` gives a `MaybeUninit` it wrote.
    let written = unsafe { uninit.assume_init() };
    println!(
        "{} {} {:?} {written:?}",
        offset(&wrapping.0, first),
        offset(&written, first),
        wrapping.0,
    );
    let make = maker(Cow::from(&array[1..]));
    let made = make();
    println!("{} {made:?}", offset(&made, first));
    let shown = showing(Cow::from(&array[2..]));
    println!(
        "{} {}",
        offset(&shown.held, first),
        shown.shower.shown(&shown.held),
    );
}
