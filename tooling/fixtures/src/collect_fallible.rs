//! Collecting into `Option<C>` or `Result<C, E>` builds `C` from the items before the one that
//! stops it, drops the rest of the iterator, then drops what it built. A map or a set of the
//! tree sorts what it is built from and keeps the last of equal keys.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::future::{Future, ready};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

impl std::fmt::Debug for Noisy {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "Noisy({})", self.0)
    }
}

/// A key that says when it is compared, and that two keys of one value are equal.
#[derive(Debug)]
struct Loud(u32);

impl PartialEq for Loud {
    fn eq(&self, other: &Self) -> bool {
        println!("eq {} {}", self.0, other.0);
        self.0 == other.0
    }
}

impl Eq for Loud {}

impl PartialOrd for Loud {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Loud {
    fn cmp(&self, other: &Self) -> Ordering {
        println!("cmp {} {}", self.0, other.0);
        self.0.cmp(&other.0)
    }
}

fn items(stop: u32) -> impl Iterator<Item = Option<(u32, Noisy)>> {
    [5, 2, 7, 2, 9, 4]
        .into_iter()
        .enumerate()
        .map(move |(index, key)| {
            let value = u32::try_from(index).unwrap_or(0);
            (value != stop).then(|| (key, Noisy(value)))
        })
}

pub fn main() {
    let found: Option<BTreeMap<u32, Noisy>> = items(9).collect();
    println!("{found:?}");
    drop(found);
    let stopped: Option<BTreeMap<u32, Noisy>> = items(4).collect();
    println!("{stopped:?}");
    let stopped: Option<HashMap<u32, Noisy>> = items(1).collect();
    println!("{}", stopped.is_none());
    let set: Option<BTreeSet<u32>> = [Some(3), Some(1), Some(3)].into_iter().collect();
    println!("{set:?}");
    let hashed: Option<HashSet<u32>> = [Some(3), None].into_iter().collect();
    println!("{hashed:?}");
    let deque: Option<VecDeque<Noisy>> = [Some(Noisy(10)), None, Some(Noisy(11))]
        .into_iter()
        .collect();
    println!("{deque:?}");
    let heap: Option<BinaryHeap<u32>> = [Some(4), Some(9), Some(1)].into_iter().collect();
    println!("{heap:?}");

    let result: Result<BTreeSet<u32>, String> =
        [Ok(2), Err("two".to_owned()), Ok(1)].into_iter().collect();
    println!("{result:?}");
    let result: Result<Vec<Noisy>, String> = [Ok(Noisy(20)), Ok(Noisy(21)), Err("stop".to_owned())]
        .into_iter()
        .collect();
    println!("{result:?}");
    let text: Option<String> = ["ab", "cd"].into_iter().map(Some).collect();
    println!("{text:?}");
    let text: Result<String, u8> = [Ok('x'), Err(3), Ok('y')].into_iter().collect();
    println!("{text:?}");
    let checked: Option<()> = [Some(()), None, Some(())].into_iter().collect();
    println!("{checked:?}");
    let checked: Result<(), String> = [Ok(()), Err("no".to_owned()), Ok(())].into_iter().collect();
    println!("{checked:?}");

    let tree: BTreeMap<Loud, u32> = [(Loud(3), 0), (Loud(1), 1), (Loud(3), 2), (Loud(2), 3)]
        .into_iter()
        .collect();
    println!("{tree:?}");
    let tree = BTreeMap::from([(Loud(8), 'a'), (Loud(8), 'b')]);
    println!("{tree:?}");
    let set: BTreeSet<Loud> = [Loud(4), Loud(1), Loud(4)].into_iter().collect();
    println!("{set:?}");

    let mut future = pin!(ready(Noisy(30)));
    let mut context = Context::from_waker(Waker::noop());
    let polled = future.as_mut().poll(&mut context);
    println!("{} {}", polled.is_ready(), polled.is_pending());
    drop(polled);
    let unpolled = ready(Noisy(31));
    drop(unpolled);
}

pub async fn panic_case_ready_polled_twice() {
    println!("{}", ready(4).await + ready(5).await);
    let mut future = pin!(ready(1));
    let mut context = Context::from_waker(Waker::noop());
    let first = future.as_mut().poll(&mut context);
    println!("{}", matches!(first, Poll::Ready(1)));
    let _ = future.as_mut().poll(&mut context);
}
