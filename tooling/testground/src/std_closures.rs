//! Covers: fixtures::std_drop_closures_rest, fixtures::std_drop_hooks, fixtures::std_drop_room.
//! A closure that owns a value, handed to each standard function that takes one and is no
//! iterator's or option's method: dropped as the call returns, called or not, and as a panic
//! unwinds out of it, and cloned with a split it searches by; a panic hook dropped as `set_hook`
//! replaces it or what `take_hook` gives drops; a thread local's value as `set` and `replace`
//! replace it; and room reserved in a collection, which moves its values and drops none, and
//! duplicates a keyed `from` replaces.

use std::cell::{Cell, Ref, RefCell, RefMut};
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

use crate::kit::{Loud, owning};

thread_local! {
    static HELD: RefCell<Loud> = const { RefCell::new(Loud("thread first")) };
    static COUNT: Cell<u32> = const { Cell::new(1) };
}

fn entries() {
    let mut tree = BTreeMap::new();
    tree.entry(1)
        .or_insert_with(owning!("tree or_insert_with", || 10));
    tree.entry(1)
        .or_insert_with(owning!("tree or_insert_with uncalled", || 20));
    tree.entry(2)
        .or_insert_with_key(owning!("tree or_insert_with_key", |key| key * 10));
    tree.entry(1)
        .and_modify(owning!("tree and_modify", |value| *value += 1));
    tree.entry(3)
        .and_modify(owning!("tree and_modify uncalled", |value| *value += 1));
    let mut map = HashMap::new();
    map.entry(1)
        .or_insert_with_key(owning!("map or_insert_with_key", |key| key * 10));
    map.entry(1)
        .and_modify(owning!("map and_modify", |value| *value += 1));
    println!("tree {tree:?} map {map:?}");
    let mut deque = VecDeque::from([1, 2, 3]);
    deque.retain(owning!("deque retain", |value| value % 2 == 1));
    let mut heap = BinaryHeap::from([1, 2, 3]);
    heap.retain(owning!("heap retain", |value| value % 2 == 1));
    let mut tree = BTreeMap::from([(1, 1), (2, 2)]);
    tree.retain(owning!("tree retain", |key, _value| key % 2 == 1));
    let mut set = BTreeSet::from([1, 2]);
    set.retain(owning!("tree set retain", |key| key % 2 == 1));
    let mut map = HashMap::from([(1, 1)]);
    map.retain(owning!("map retain", |key, _value| key % 2 == 1));
    let mut hashed = HashSet::from([1]);
    hashed.retain(owning!("hash set retain", |key| key % 2 == 1));
    let mut values = vec![1, 2];
    values.resize_with(4, owning!("vec resize_with", || 0));
    println!(
        "retained {deque:?} {} {tree:?} {set:?} {map:?} {hashed:?} {values:?}",
        heap.len()
    );
}

#[expect(
    clippy::double_ended_iterator_last,
    reason = "`last` of a cloned split is what is held to Rust's"
)]
fn cells_slices_text() {
    let cell = RefCell::new(1);
    let old = cell.replace_with(owning!("replace_with", |value| *value + 1));
    println!("replace_with gave {old}, holds {}", cell.borrow());
    let pairs = RefCell::new((1, 2));
    let first = Ref::map(pairs.borrow(), owning!("Ref::map", |pair| &pair.0));
    println!("Ref::map gave {}", *first);
    drop(first);
    let mut second = RefMut::map(
        pairs.borrow_mut(),
        owning!("RefMut::map", |pair| &mut pair.1),
    );
    *second += 1;
    drop(second);
    let sorted = [1, 3, 5, 7];
    let found = sorted.binary_search_by(owning!("binary_search_by", |value| value.cmp(&5)));
    let keyed = sorted.binary_search_by_key(&6, owning!("binary_search_by_key", |value| *value));
    println!("pairs {:?} found {found:?} {keyed:?}", pairs.borrow());
    let mut filled = [0; 3];
    let mut next = 0;
    filled.fill_with(owning!("fill_with", || {
        next += 1;
        next
    }));
    let made: [usize; 3] = std::array::from_fn(owning!("from_fn", |index| index * 2));
    let mapped = [1, 2, 3].map(owning!("array map", |value| value + 1));
    println!("filled {filled:?} {made:?} {mapped:?}");
    let found = "a1b".find(owning!("str find", |character: char| character.is_ascii_digit()));
    let parts: Vec<&str> = "a1b2c"
        .split(owning!("str split", |character: char| character.is_ascii_digit()))
        .collect();
    let trimmed =
        "11a11".trim_matches(owning!("str trim_matches", |character: char| character == '1'));
    println!("text {found:?} {parts:?} {trimmed}");
    let mut split = "a1b2c".split(owning!("str split cloned", |character: char| {
        character.is_ascii_digit()
    }));
    split.next();
    let copy = split.clone();
    println!(
        "cloned split {:?} {:?}",
        copy.collect::<Vec<_>>(),
        split.last()
    );
}

fn hooks_and_locals() {
    let first = Loud("first hook value");
    std::panic::set_hook(Box::new(move |_| println!("hook holding {}", first.0)));
    let second = Loud("second hook value");
    std::panic::set_hook(Box::new(move |_| println!("hook holding {}", second.0)));
    println!("second hook set");
    drop(std::panic::take_hook());
    println!("hook dropped");
    HELD.set(Loud("thread second"));
    HELD.with_borrow(|held| println!("thread holds {}", held.0));
    let read = HELD.try_with(owning!("try_with capture", |held| held.borrow().0));
    let replaced = HELD.replace(Loud("thread third"));
    println!("try_with read {read:?} replaced {}", replaced.0);
    drop(replaced);
    COUNT.update(owning!("update capture", |count| count + 1));
    println!("update gave {}", COUNT.get());
}

fn room() {
    let mut map = HashMap::from([(1, Loud("map value"))]);
    map.reserve(64);
    let mut set = HashSet::from([Loud("set element")]);
    set.reserve(64);
    let mut deque = VecDeque::from([Loud("deque front"), Loud("deque back")]);
    deque.rotate_left(1);
    deque.reserve(64);
    deque.reserve_exact(256);
    let mut heap = BinaryHeap::from([Loud("heap low"), Loud("heap high")]);
    heap.reserve(64);
    heap.reserve_exact(256);
    println!(
        "reserved {} {} {:?} {:?}",
        map.len(),
        set.len(),
        deque.front().map(|value| value.0),
        heap.peek().map(|value| value.0)
    );
    drop((map, set, deque, heap));
    let tree = BTreeMap::from([(1, Loud("tree first")), (1, Loud("tree replacement"))]);
    let tree_set = BTreeSet::from([Loud("tree set twice"), Loud("tree set twice")]);
    let map = HashMap::from([(1, Loud("map first")), (1, Loud("map replacement"))]);
    let hash_set = HashSet::from([Loud("hash set twice"), Loud("hash set twice")]);
    let heap = BinaryHeap::from([Loud("from heap a"), Loud("from heap b")]);
    println!(
        "from {} {} {} {} {}",
        tree.len(),
        tree_set.len(),
        map.len(),
        hash_set.len(),
        heap.len()
    );
}

pub fn main() {
    entries();
    cells_slices_text();
    hooks_and_locals();
    room();
}

pub fn panic_case_tree_or_insert_with() {
    let mut tree: BTreeMap<i32, i32> = BTreeMap::new();
    tree.entry(1)
        .or_insert_with(owning!("tree or_insert_with panicking", || panic!(
            "or_insert_with panics"
        )));
}

pub fn panic_case_and_modify() {
    let mut tree = BTreeMap::from([(1, 1)]);
    tree.entry(1)
        .and_modify(owning!("tree and_modify panicking", |_value| panic!(
            "and_modify panics"
        )));
}

pub fn panic_case_replace_with() {
    let cell = RefCell::new(1);
    cell.replace_with(owning!("replace_with panicking", |_value| panic!(
        "replace_with panics"
    )));
}

pub fn panic_case_binary_search_by() {
    let _ = [1, 2, 3].binary_search_by(owning!("binary_search_by panicking", |_value| panic!(
        "binary_search_by panics"
    )));
}

pub fn panic_case_from_fn() {
    let _made: [usize; 3] = std::array::from_fn(owning!("from_fn panicking", |index| {
        if index == 1 {
            panic!("from_fn panics");
        }
        index
    }));
}

pub fn panic_case_str_split() {
    let _parts: Vec<&str> = "ab"
        .split(owning!("str split panicking", |_character: char| -> bool {
            panic!("split panics")
        }))
        .collect();
}

pub fn panic_case_deque_retain() {
    let mut deque = VecDeque::from([1, 2]);
    deque.retain(owning!("deque retain panicking", |_value| panic!(
        "deque retain panics"
    )));
}
