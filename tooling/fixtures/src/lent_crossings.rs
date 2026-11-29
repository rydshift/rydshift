//! Closures generic code takes as functions, named by what crosses to it and back: trait objects
//! of traits with supertraits of the crate's, `Display` and `Iterator`, its item bound by the
//! trait or by the object of an impl over the crate's iterator or the standard library's, whose
//! methods take their receiver as `Rc<Self>`, `Box<Self>` and `Pin<&mut Self>` and a place of the
//! closure lent mutably; every collection lent mutably; and a tree's entry, a map's entry and a
//! heap's guard generic code gives back of a collection it was lent, whose writes reach the
//! caller's.

use std::cmp::Ordering;
use std::collections::binary_heap::PeekMut;
use std::collections::{
    BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, LinkedList, VecDeque, btree_map, hash_map,
};
use std::fmt::{self, Display};
use std::hash::{Hash, Hasher};
use std::pin::Pin;
use std::rc::Rc;

fn step(by: u8) -> impl Fn(u8) -> u8 + Clone + 'static {
    move |value| value.wrapping_add(by)
}

fn offset(base: i32, by: i32) -> impl Fn() -> i32 + Clone + 'static {
    move || base + by
}

trait Named {
    fn name(&self) -> String;
}

trait Source<F> {
    fn source(&self) -> F;
}

trait Runner<F: Fn(u8) -> u8>: Named + Source<F> + Display {
    fn run(&self, function: &F) -> u8;
}

struct Machine<F>(u8, F);

impl<F> Named for Machine<F> {
    fn name(&self) -> String {
        format!("machine {}", self.0)
    }
}

impl<F: Clone> Source<F> for Machine<F> {
    fn source(&self) -> F {
        self.1.clone()
    }
}

impl<F> Display for Machine<F> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "<{}>", self.0)
    }
}

impl<F: Fn(u8) -> u8 + Clone> Runner<F> for Machine<F> {
    fn run(&self, function: &F) -> u8 {
        function(self.0).wrapping_add((self.1)(1))
    }
}

fn run_named<F: Fn(u8) -> u8>(runner: Box<dyn Runner<F>>, function: F) -> String {
    let made = runner.source();
    format!(
        "{} {} {} {runner}",
        runner.name(),
        runner.run(&function),
        made(2)
    )
}

trait Stepper<F: Fn() -> i32>: Iterator<Item = F> {
    fn label(&self) -> i32;
}

struct Steps<F>(std::vec::IntoIter<F>, i32);

impl<F> Iterator for Steps<F> {
    type Item = F;

    fn next(&mut self) -> Option<F> {
        self.0.next()
    }
}

impl<F: Fn() -> i32> Stepper<F> for Steps<F> {
    fn label(&self) -> i32 {
        self.1
    }
}

fn stepped<F: Fn() -> i32>(steps: &mut dyn Stepper<F>) -> i32 {
    steps.next().map_or(-1, |function| function()) + steps.label()
}

trait Loose<F: Fn() -> i32>: Iterator {
    fn weight(&self) -> i32;
}

impl<F: Fn() -> i32> Loose<F> for Steps<F> {
    fn weight(&self) -> i32 {
        self.1 * 2
    }
}

impl<F: Fn() -> i32> Loose<F> for std::vec::IntoIter<F> {
    fn weight(&self) -> i32 {
        i32::try_from(self.len()).unwrap_or(i32::MAX)
    }
}

fn loosely<F: Fn() -> i32>(steps: &mut dyn Loose<F, Item = F>) -> i32 {
    steps.next().map_or(-1, |function| function()) + steps.weight()
}

trait Receivers<F: Fn() -> i32> {
    fn shared(self: Rc<Self>, function: &F) -> i32;
    fn boxed(self: Box<Self>, function: F) -> i32;
    fn pinned(self: Pin<&mut Self>, function: &F) -> i32;
    fn written(&self, slot: &mut F, with: F, count: &mut u8);
}

struct Holder(i32);

impl<F: Fn() -> i32> Receivers<F> for Holder {
    fn shared(self: Rc<Self>, function: &F) -> i32 {
        function() + self.0 + Rc::strong_count(&self) as i32
    }

    fn boxed(self: Box<Self>, function: F) -> i32 {
        function() * self.0
    }

    fn pinned(mut self: Pin<&mut Self>, function: &F) -> i32 {
        self.0 += 1;
        function() + self.0
    }

    fn written(&self, slot: &mut F, with: F, count: &mut u8) {
        *slot = with;
        *count += 1;
    }
}

fn counted<F: Fn() -> i32>(object: Rc<dyn Receivers<F>>, function: F) -> i32 {
    object.shared(&function)
}

fn boxed<F: Fn() -> i32>(object: Box<dyn Receivers<F>>, function: F) -> i32 {
    object.boxed(function)
}

fn pinned<F: Fn() -> i32>(object: Pin<&mut dyn Receivers<F>>, function: F) -> i32 {
    object.pinned(&function)
}

fn written<F: Fn() -> i32>(object: &dyn Receivers<F>, slot: &mut F, with: F) -> u8 {
    let mut count = 0;
    object.written(slot, with, &mut count);
    count
}

fn objects() {
    println!("{}", run_named(Box::new(Machine(3, step(1))), step(2)));
    let mut steps = Steps(vec![offset(10, 1), offset(10, 2)].into_iter(), 100);
    println!("{} {}", stepped(&mut steps), stepped(&mut steps));
    let mut steps = Steps(vec![offset(10, 3), offset(10, 4)].into_iter(), 50);
    println!("{} {}", loosely(&mut steps), loosely(&mut steps));
    let mut iterated = vec![offset(10, 5), offset(10, 6), offset(10, 7)].into_iter();
    println!("{} {}", loosely(&mut iterated), iterated.len());
    println!("{}", counted(Rc::new(Holder(4)), offset(20, 1)));
    println!("{}", boxed(Box::new(Holder(5)), offset(20, 2)));
    let mut holder = Holder(6);
    println!(
        "{} {}",
        pinned(Pin::<&mut Holder>::new(&mut holder), offset(20, 3)),
        holder.0
    );
    let mut slot = offset(20, 4);
    println!(
        "{} {}",
        written(&Holder(0), &mut slot, offset(20, 5)),
        slot()
    );
}

#[derive(Clone)]
struct Keyed<F> {
    id: u8,
    run: F,
}

impl<F> PartialEq for Keyed<F> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl<F> Eq for Keyed<F> {}

impl<F> Hash for Keyed<F> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl<F> PartialOrd for Keyed<F> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<F> Ord for Keyed<F> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.id.cmp(&other.id)
    }
}

fn pushed_deque<F: Fn() -> i32>(deque: &mut VecDeque<F>, function: F) -> usize {
    deque.push_front(function);
    deque.len()
}

fn pushed_list<F: Fn() -> i32>(list: &mut LinkedList<F>, function: F) -> usize {
    list.push_back(function);
    list.len()
}

fn put_tree<F: Fn() -> i32>(map: &mut BTreeMap<u8, F>, key: u8, function: F) -> i32 {
    map.insert(key, function).map_or(0, |old| old())
}

fn inserted_set<F: Fn() -> i32>(set: &mut HashSet<Keyed<F>>, keyed: Keyed<F>) -> bool {
    set.insert(keyed)
}

fn inserted_tree_set<F: Fn() -> i32>(set: &mut BTreeSet<Keyed<F>>, keyed: Keyed<F>) -> bool {
    set.insert(keyed)
}

fn pushed_heap<F: Fn() -> i32>(heap: &mut BinaryHeap<Keyed<F>>, keyed: Keyed<F>) -> usize {
    heap.push(keyed);
    heap.len()
}

fn collections() {
    let base = 30;
    let mut deque = VecDeque::from([offset(base, 1)]);
    println!("{}", pushed_deque(&mut deque, offset(base, 2)));
    println!(
        "{:?}",
        deque.iter().map(|function| function()).collect::<Vec<_>>()
    );
    let mut list = LinkedList::from([offset(base, 3)]);
    println!("{}", pushed_list(&mut list, offset(base, 4)));
    println!(
        "{:?}",
        list.iter().map(|function| function()).collect::<Vec<_>>()
    );
    let mut tree = BTreeMap::from([(1, offset(base, 5))]);
    println!(
        "{} {}",
        put_tree(&mut tree, 1, offset(base, 6)),
        put_tree(&mut tree, 2, offset(base, 7))
    );
    println!(
        "{:?}",
        tree.iter()
            .map(|(key, function)| (*key, function()))
            .collect::<Vec<_>>()
    );
    let mut set = HashSet::from([Keyed {
        id: 1,
        run: offset(base, 8),
    }]);
    println!(
        "{}",
        inserted_set(
            &mut set,
            Keyed {
                id: 2,
                run: offset(base, 9)
            }
        )
    );
    println!(
        "{}",
        inserted_set(
            &mut set,
            Keyed {
                id: 1,
                run: offset(base, 10)
            }
        )
    );
    let mut ids: Vec<(u8, i32)> = set.iter().map(|keyed| (keyed.id, (keyed.run)())).collect();
    ids.sort_unstable_by_key(|(id, _)| *id);
    println!("{ids:?}");
    let mut ordered = BTreeSet::from([Keyed {
        id: 5,
        run: offset(base, 11),
    }]);
    println!(
        "{}",
        inserted_tree_set(
            &mut ordered,
            Keyed {
                id: 3,
                run: offset(base, 12)
            }
        )
    );
    println!(
        "{:?}",
        ordered
            .iter()
            .map(|keyed| (keyed.id, (keyed.run)()))
            .collect::<Vec<_>>()
    );
    let mut heap = BinaryHeap::from([Keyed {
        id: 4,
        run: offset(base, 13),
    }]);
    println!(
        "{}",
        pushed_heap(
            &mut heap,
            Keyed {
                id: 9,
                run: offset(base, 14)
            }
        )
    );
    println!("{:?}", heap.peek().map(|keyed| (keyed.id, (keyed.run)())));
}

fn tree_entry_of<F: Fn() -> i32>(
    map: &mut BTreeMap<u8, F>,
    key: u8,
) -> btree_map::Entry<'_, u8, F> {
    map.entry(key)
}

fn hash_entry_of<F: Fn() -> i32>(map: &mut HashMap<u8, F>, key: u8) -> hash_map::Entry<'_, u8, F> {
    map.entry(key)
}

fn top_of<F: Fn() -> i32>(heap: &mut BinaryHeap<Keyed<F>>) -> Option<PeekMut<'_, Keyed<F>>> {
    heap.peek_mut()
}

fn given_back() {
    let base = 40;
    let mut tree = BTreeMap::from([(5, offset(base, 1))]);
    println!(
        "{}",
        tree_entry_of(&mut tree, 3).or_insert(offset(base, 2))()
    );
    println!(
        "{}",
        tree_entry_of(&mut tree, 5).or_insert(offset(base, 3))()
    );
    println!(
        "{:?}",
        tree.iter()
            .map(|(key, function)| (*key, function()))
            .collect::<Vec<_>>()
    );
    let mut hashed = HashMap::new();
    println!(
        "{}",
        hash_entry_of(&mut hashed, 1).or_insert(offset(base, 4))()
    );
    println!("{:?}", hashed.get(&1).map(|function| function()));
    let mut heap = BinaryHeap::from([
        Keyed {
            id: 3,
            run: offset(base, 5),
        },
        Keyed {
            id: 8,
            run: offset(base, 6),
        },
    ]);
    if let Some(mut top) = top_of(&mut heap) {
        println!("top {}", (top.run)());
        top.id = 1;
    }
    println!(
        "{:?}",
        heap.into_sorted_vec()
            .iter()
            .map(|keyed| (keyed.id, (keyed.run)()))
            .collect::<Vec<_>>()
    );
}

pub fn main() {
    objects();
    collections();
    given_back();
    println!("end");
}
