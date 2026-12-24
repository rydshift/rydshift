//! The addresses of what generic code is lent by a bound of `Index`, `Deref`, `AsRef` or `Borrow`:
//! by the standard library's impls for its collections, its pointers and its guards, and by the
//! program's own, each as how far what is lent lies from another part of the same place.

use std::borrow::{Borrow, Cow};
use std::cell::{LazyCell, RefCell};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::ops::{Deref, DerefMut, Index, IndexMut, Range};
use std::pin::Pin;
use std::rc::Rc;
use std::slice::SliceIndex;
use std::sync::{Arc, LazyLock, Mutex, RwLock};

fn address<T: ?Sized>(place: &T) -> usize {
    std::ptr::from_ref(place).addr()
}

fn mutable_address(place: &mut u32) -> usize {
    std::ptr::from_mut(place).addr()
}

/// How far the elements at 0 and 2 of anything indexed by position lie apart.
fn stride<C: Index<usize> + ?Sized>(row: &C) -> usize {
    address(&row[2]) - address(&row[0])
}

/// The same of what gives numbers, whose type the bound names.
fn numbers<C: Index<usize, Output = u32>>(row: &C) -> (usize, u32) {
    (address(&row[2]) - address(&row[0]), row[1])
}

/// Whether the value of a key lies in one place however often it is looked up.
fn steady<K, C: Index<K>>(map: &C, first: K, again: K) -> bool {
    address(&map[first]) == address(&map[again])
}

/// How far a range of a row starts from all of it.
fn range<C>(row: &C, part: Range<usize>, whole: Range<usize>) -> usize
where
    C: Index<Range<usize>>,
{
    address(&row[part]) - address(&row[whole])
}

/// Where what `holder` dereferences to lies.
fn target<P: Deref>(holder: &P) -> usize {
    address(&**holder)
}

fn number<P: Deref<Target = u32>>(holder: &P) -> (usize, u32) {
    (address(&**holder), **holder)
}

fn viewed<V: AsRef<T>, T: ?Sized>(holder: &V) -> usize {
    address(holder.as_ref())
}

fn borrowed<V: Borrow<T>, T: ?Sized>(holder: &V) -> usize {
    address(holder.borrow())
}

/// How far what is lent to change lies from what is lent to read.
#[expect(
    clippy::unnecessary_mut_passed,
    reason = "the case hands a `&mut`, whose address it reads, where a shared reference would do"
)]
fn changed<C: IndexMut<usize>>(row: &mut C) -> usize {
    let at = address(&row[1]);
    address(&mut row[2]) - at
}

#[expect(
    clippy::unnecessary_mut_passed,
    reason = "the case hands a `&mut`, whose address it reads, where a shared reference would do"
)]
fn changed_target<P: DerefMut>(holder: &mut P) -> bool {
    let at = address(&**holder);
    address(&mut **holder) == at
}

/// The same through another generic function.
fn twice<C: Index<usize>>(row: &C) -> usize {
    stride(row) * 2
}

struct Grid {
    corner: u64,
    cells: [u32; 4],
}

impl Index<usize> for Grid {
    type Output = u32;
    fn index(&self, at: usize) -> &u32 {
        &self.cells[at]
    }
}

impl Deref for Grid {
    type Target = u64;
    fn deref(&self) -> &u64 {
        &self.corner
    }
}

impl AsRef<u32> for Grid {
    fn as_ref(&self) -> &u32 {
        &self.cells[3]
    }
}

impl Borrow<u64> for Grid {
    fn borrow(&self) -> &u64 {
        &self.corner
    }
}

fn indexed() {
    let vector = vec![1u32, 2, 3];
    let array = [1u16, 2, 3];
    let deque = VecDeque::from([1u64, 2, 3]);
    println!(
        "strides {} {} {}",
        stride(&vector),
        stride(&array),
        stride(&deque)
    );
    println!("slice {}", stride(&vector[..]));
    println!(
        "numbers {:?} {:?}",
        numbers(&vector),
        numbers(&[4u32, 5, 6])
    );
    println!("pairs {}", stride(&vec![(1u8, 2u32), (3, 4), (5, 6)]));
    println!("twice {}", twice(&vector));
    println!("array starts {}", address(&array[0]) == address(&array));
    println!(
        "ranges {} {}",
        range(&vector, 1..2, 0..3),
        range(&array, 2..3, 0..3)
    );
    println!(
        "same {}",
        address(&vector[1]) - address(&vector[0]) == stride(&vector) / 2
    );
    let hashed = HashMap::from([("one", 1u32), ("two", 2)]);
    let ordered = BTreeMap::from([(1u8, 10u32), (2, 20)]);
    println!(
        "maps {} {}",
        steady(&hashed, "one", "one"),
        steady(&ordered, &1, &1)
    );
    println!(
        "map values {} {}",
        address(&hashed["two"]) == address(&hashed["one"]),
        address(&ordered[&2]) - address(&ordered[&1])
    );
}

fn dereferenced() {
    let boxed = Box::new(1u32);
    let counted = Rc::new(2u32);
    let shared = Arc::new(3u32);
    println!(
        "pointers {} {} {}",
        number(&boxed).0 == address(&*boxed),
        target(&counted) == address(&*counted),
        target(&shared) == target(&Arc::clone(&shared))
    );
    println!("read {} {}", number(&boxed).1, number(&counted).1);
    let number_held = 7u32;
    println!(
        "reference {}",
        target(&&number_held) == address(&number_held)
    );
    let cell = RefCell::new(4u32);
    let lent = cell.borrow();
    println!("guard {}", target(&lent) == address(&*lent));
    drop(lent);
    let locked = Mutex::new(5u32);
    let guard = locked
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    println!("lock {}", target(&guard) == address(&*guard));
    drop(guard);
    let lock = RwLock::new(6u32);
    let read = lock.read().unwrap_or_else(|poisoned| poisoned.into_inner());
    println!("read lock {}", target(&read) == address(&*read));
    drop(read);
    let vector = vec![1u32, 2];
    println!("vector {}", target(&vector) == address(&vector[0]));
    let text = String::from("text");
    println!("text {}", target(&text) == address(text.as_str()));
    let pinned = Box::pin(9u32);
    println!(
        "pinned {} {}",
        target(&pinned) == address(&*pinned),
        *pinned
    );
    println!(
        "pinned as {}",
        address(pinned.as_ref().get_ref()) == address(&*pinned)
    );
    let mut held = 10u32;
    let at = address(&held);
    let mut lent = Pin::new(&mut held);
    println!("pinned lent {}", address(lent.as_ref().get_ref()) == at);
    lent.set(11);
    println!("pinned into {}", address(lent.into_ref().get_ref()) == at);
    let shared = Pin::new(&held);
    println!("pinned shared {} {held}", address(shared.get_ref()) == at);
    println!("pinned bound {}", target(&shared) == at);
    let plain = Box::new(13u32);
    println!(
        "called {} {}",
        address(plain.deref()) == address(&*plain),
        plain.deref()
    );
    let counted = Rc::pin(12u32);
    println!(
        "pinned counted {}",
        address(counted.as_ref().get_ref()) == address(&*counted)
    );
    println!(
        "pinned called {}",
        address(Pin::as_ref(&counted).get_ref()) == address(&*counted)
    );
    let mut changing = Box::new(8u32);
    println!("changed {}", changed_target(&mut changing));
    let at = address(&*changing);
    *changing.deref_mut() += 1;
    println!(
        "changed called {} {changing}",
        mutable_address(changing.deref_mut()) == at
    );
    let mut pinned = Box::pin(14u32);
    let at = address(&*pinned);
    *pinned.deref_mut() += 1;
    *pinned.as_mut().get_mut() += 1;
    println!(
        "changed pinned {} {} {pinned}",
        mutable_address(pinned.deref_mut()) == at,
        mutable_address(pinned.as_mut().get_mut()) == at
    );
}

fn lent() {
    let vector = vec![1u32, 2];
    let array = [1u32, 2];
    let boxed = Box::new(3u32);
    println!(
        "viewed {} {} {}",
        viewed::<_, [u32]>(&vector) == address(&vector[0]),
        viewed::<_, [u32]>(&array) == address(&array),
        viewed::<_, u32>(&boxed) == address(&*boxed)
    );
    let number = 4u32;
    println!(
        "borrowed {} {} {}",
        borrowed::<u32, u32>(&number) == address(&number),
        borrowed::<_, [u32]>(&vector) == address(&vector[0]),
        borrowed::<_, u32>(&boxed) == address(&*boxed)
    );
    let text = String::from("text");
    println!(
        "text {} {}",
        viewed::<_, str>(&text) == address(text.as_str()),
        borrowed::<_, str>(&text) == address(text.as_str())
    );
}

fn own() {
    let grid = Grid {
        corner: 9,
        cells: [1, 2, 3, 4],
    };
    println!("own strides {} {:?}", stride(&grid), numbers(&grid));
    println!(
        "own parts {} {} {}",
        target(&grid) == address(&grid.corner),
        viewed::<_, u32>(&grid) == address(&grid.cells[3]),
        borrowed::<_, u64>(&grid) == address(&grid.corner)
    );
}

/// Where what a row gives at an index of any type starts, from the start of the row.
#[expect(
    clippy::ptr_arg,
    reason = "the case reads what the reference lends through the type that owns it"
)]
fn reached<T, I: SliceIndex<[T]>>(row: &Vec<T>, index: I) -> usize {
    address(&row[index]) - address(&row[..])
}

/// The same through the bound the row's own `Index` meets for that index.
fn reached_by_bound<T, I>(row: &Vec<T>, index: I) -> usize
where
    I: SliceIndex<[T]>,
{
    fn within<C: Index<I>, I>(row: &C, index: I) -> usize {
        address(&row[index])
    }
    within(row, index) - address(&row[..])
}

fn by_any_index() {
    let row = vec![1u32, 2, 3];
    println!("any index {} {}", reached(&row, 2), reached(&row, 1..3));
    println!(
        "any bound {} {}",
        reached_by_bound(&row, 2),
        reached_by_bound(&row, 1..)
    );
}

/// What a lazy cell or lock makes lies at the same place of it each time it is read.
fn made_lazily() {
    let cell = LazyCell::new(|| 7u32);
    let lock = LazyLock::new(|| 8u64);
    println!(
        "lazy cell {} {}",
        target(&cell) == address(&*cell),
        target(&cell) - address(&cell)
    );
    println!(
        "lazy lock {} {}",
        target(&lock) == address(&*lock),
        target(&lock) - address(&lock)
    );
}

/// What a `Cow` lends lies where what it borrows does, or where it holds what it owns.
#[expect(
    clippy::useless_vec,
    reason = "the case reads the addresses of a vector's elements, which lie in its buffer"
)]
fn borrowed_or_owned() {
    let numbers = vec![1u32, 2, 3];
    let part: Cow<[u32]> = Cow::Borrowed(&numbers[1..]);
    let whole: Cow<[u32]> = Cow::Owned(vec![4u32, 5]);
    println!(
        "cow slices {} {} {}",
        target(&part) - address(&numbers[0]),
        target(&whole) == address(&whole[0]),
        address(&whole[1]) - address(&whole[0])
    );
    let word = String::from("word");
    let tail: Cow<str> = Cow::Borrowed(&word[1..]);
    let own: Cow<str> = Cow::Owned(String::from("own"));
    println!(
        "cow texts {} {}",
        target(&tail) - address(word.as_str()),
        target(&own) == address(&*own)
    );
    let number = 5u32;
    let value: Cow<u32> = Cow::Borrowed(&number);
    let held: Cow<u32> = Cow::Owned(6);
    println!(
        "cow values {} {}",
        target(&value) == address(&number),
        target(&held) - address(&held)
    );
    println!(
        "cow read {:?} {:?} {} {}",
        part,
        value,
        *value + *held,
        value == held.clone()
    );
    println!("cow owned {} {}", value.into_owned(), held.into_owned());
}

/// A counted pointer to a struct, whose parts lie in the allocation its clones share.
fn counted() {
    let grid = Rc::new(Grid {
        corner: 9,
        cells: [1, 2, 3, 4],
    });
    let again = Rc::clone(&grid);
    println!(
        "counted {} {} {}",
        target(&grid) == address(&*again),
        address(&grid.corner) == address(&again.corner),
        address(&grid.cells[3]) - address(&again.cells[1])
    );
}

pub fn main() {
    counted();
    by_any_index();
    made_lazily();
    borrowed_or_owned();
    indexed();
    dereferenced();
    lent();
    own();
    let mut vector = vec![1u32, 2, 3];
    let mut array = [1u64, 2, 3];
    println!("changed {} {}", changed(&mut vector), changed(&mut array));
}
