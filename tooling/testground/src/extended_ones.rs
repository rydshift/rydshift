//! Covers: fixtures::extend_one_reserve.
//!
//! `Extend::extend_one` and `extend_reserve`: each impl's own, or Rust's defaults, called
//! directly, through a bound, and by `partition`, `unzip` and a tuple's `extend`, which reserve
//! for the hint and hand each field one item at a time; and the standard library's own, which
//! grow each collection's room as Rust's do. Its `Extend` of references clones each item it is
//! handed where Rust's steps them through `cloned`, and copies them where through `copied`.

use std::collections::{BTreeSet, BinaryHeap, HashMap, HashSet, LinkedList, VecDeque};
use std::fmt;

/// Notes each call of its `Extend` impl's methods.
#[derive(Default, Debug)]
pub struct Log(Vec<String>);

impl Extend<u32> for Log {
    fn extend<T: IntoIterator<Item = u32>>(&mut self, iter: T) {
        for item in iter {
            self.0.push(format!("extend {item}"));
        }
    }
    fn extend_one(&mut self, item: u32) {
        self.0.push(format!("one {item}"));
    }
    fn extend_reserve(&mut self, additional: usize) {
        self.0.push(format!("reserve {additional}"));
    }
}

/// Writes only `extend`, which Rust's defaults of the other two reach.
#[derive(Default, Debug)]
pub struct Plain(Vec<u32>);

impl Extend<u32> for Plain {
    fn extend<T: IntoIterator<Item = u32>>(&mut self, iter: T) {
        for item in iter {
            self.0.push(item * 10);
        }
    }
}

/// Counts down from what it holds, in pairs, and says it holds at least two.
pub struct Hinted(pub u32);

impl Iterator for Hinted {
    type Item = (u32, u32);
    fn next(&mut self) -> Option<(u32, u32)> {
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some((self.0, self.0 * 10))
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (2, None)
    }
}

/// A `Copy` value whose own `clone` says it is called.
#[derive(Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Noisy(pub u32);

#[expect(
    clippy::non_canonical_clone_impl,
    reason = "the fixture's clone says it is called, which `Extend` of references reaches"
)]
impl Clone for Noisy {
    fn clone(&self) -> Self {
        println!("clone {}", self.0);
        *self
    }
}

fn extended_by_references<E: for<'a> Extend<&'a Noisy> + fmt::Debug>(mut target: E) {
    let held = [Noisy(5)];
    target.extend(held.iter());
    println!("bound {target:?}");
}

fn reserve_one<E: Extend<u32>>(target: &mut E) {
    target.extend_reserve(3);
    target.extend_one(7);
}

pub fn main() {
    let (even, odd): (Log, Log) = [1_u32, 2, 3].into_iter().partition(|value| value % 2 == 0);
    println!("{even:?} {odd:?}");
    let (left, right): (Log, Log) = Hinted(3).unzip();
    println!("{left:?} {right:?}");
    let (small, large): (Vec<u32>, HashSet<u32>) = Hinted(5).unzip();
    println!(
        "{} {} {} {}",
        small.len(),
        small.capacity(),
        large.len(),
        large.capacity()
    );
    let mut pair = (Log::default(), Vec::<u32>::new());
    pair.extend([(1_u32, 2_u32), (3, 4)]);
    println!("{:?} {:?} {}", pair.0, pair.1, pair.1.capacity());
    pair.extend(Hinted(2));
    println!("{:?} {:?} {}", pair.0, pair.1, pair.1.capacity());
    let mut vector = Vec::<u32>::new();
    Extend::<u32>::extend_reserve(&mut vector, 5);
    vector.extend_one(1);
    println!("{vector:?} {}", vector.capacity());
    let mut text = String::new();
    Extend::<char>::extend_reserve(&mut text, 9);
    text.extend_one('a');
    text.extend_one("bc");
    Extend::<&str>::extend_reserve(&mut text, 40);
    println!("{text} {}", text.capacity());
    let mut map = HashMap::new();
    Extend::<(u32, u32)>::extend_reserve(&mut map, 5);
    map.extend_one((1_u32, 2_u32));
    Extend::<(u32, u32)>::extend_reserve(&mut map, 12);
    println!("{} {}", map.len(), map.capacity());
    let mut set = HashSet::new();
    Extend::<u32>::extend_reserve(&mut set, 20);
    set.extend_one(4_u32);
    println!("{} {}", set.len(), set.capacity());
    let mut deque = VecDeque::new();
    Extend::<u32>::extend_reserve(&mut deque, 6);
    deque.extend_one(1_u32);
    println!("{deque:?} {}", deque.capacity());
    let mut heap = BinaryHeap::new();
    Extend::<u32>::extend_reserve(&mut heap, 6);
    heap.extend_one(3_u32);
    println!("{} {}", heap.len(), heap.capacity());
    let mut tree = BTreeSet::new();
    Extend::<u32>::extend_reserve(&mut tree, 6);
    tree.extend_one(3_u32);
    let mut list = LinkedList::new();
    list.extend_one(3_u32);
    println!("{tree:?} {list:?}");
    let mut log = Log::default();
    reserve_one(&mut log);
    let mut plain = Plain::default();
    reserve_one(&mut plain);
    plain.extend_one(8);
    println!("{log:?} {plain:?}");
    let mut tuple = (Vec::<u32>::new(), String::new());
    Extend::<(u32, char)>::extend_reserve(&mut tuple, 3);
    tuple.extend_one((1, 'x'));
    println!("{tuple:?} {} {}", tuple.0.capacity(), tuple.1.capacity());
    let mut unit = ();
    unit.extend_one(());
    Extend::<()>::extend_reserve(&mut unit, 4);
    println!("{unit:?}");
    let noisy = [Noisy(1), Noisy(2)];
    let mut copies: Vec<Noisy> = Vec::new();
    copies.extend(noisy.iter());
    copies.extend(noisy.iter().rev());
    let mut tree: BTreeSet<Noisy> = BTreeSet::new();
    tree.extend(noisy.iter());
    let mut list: LinkedList<Noisy> = LinkedList::new();
    list.extend(noisy.iter());
    let mut heap: BinaryHeap<Noisy> = BinaryHeap::new();
    heap.extend(noisy.iter());
    let mut deque: VecDeque<Noisy> = VecDeque::new();
    deque.extend(noisy.iter());
    let mut set: HashSet<Noisy> = HashSet::new();
    set.extend(noisy.iter());
    let pairs = [(Noisy(3), Noisy(4))];
    let mut map: HashMap<Noisy, Noisy> = HashMap::new();
    map.extend(pairs.iter().map(|(key, value)| (key, value)));
    println!(
        "{copies:?} {tree:?} {list:?} {} {deque:?} {} {}",
        heap.len(),
        set.len(),
        map.len()
    );
    extended_by_references(Vec::new());
    extended_by_references(BTreeSet::new());
    extended_by_references(VecDeque::new());
}
