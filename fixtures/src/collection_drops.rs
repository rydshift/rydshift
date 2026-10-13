use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, VecDeque};
use std::rc::Rc;

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn marker(name: &str) {
    println!("after {name}");
}

pub fn main() {
    let mut values = vec![Noisy("vec-clear-a"), Noisy("vec-clear-b")];
    values.clear();
    marker("vec clear");
    let mut values = vec![
        Noisy("vec-keep"),
        Noisy("vec-truncate-a"),
        Noisy("vec-truncate-b"),
    ];
    values.truncate(1);
    marker("vec truncate");
    let mut values = vec![Noisy("vec-retain-a"), Noisy("vec-retain-b")];
    values.retain(|value| value.0.ends_with('b'));
    marker("vec retain");
    let mut values = vec![Noisy("vec-retain-mut-a"), Noisy("vec-retain-mut-b")];
    values.retain_mut(|value| value.0.ends_with('b'));
    marker("vec retain_mut");
    let mut values = vec![Noisy("same"), Noisy("same"), Noisy("different")];
    values.dedup();
    marker("vec dedup");
    let mut values = vec![Noisy("key-a"), Noisy("key-a"), Noisy("key-b")];
    values.dedup_by_key(|value| value.0);
    marker("vec dedup_by_key");
    let mut values = vec![Noisy("resize-keep"), Noisy("resize-drop")];
    values.resize(1, Noisy("resize-value"));
    marker("vec resize");
    let mut values = vec![Noisy("resize-with-keep"), Noisy("resize-with-drop")];
    values.resize_with(1, || Noisy("unused"));
    marker("vec resize_with");
    {
        let mut values = vec![Noisy("splice-a"), Noisy("splice-b"), Noisy("splice-c")];
        let mut splice = values.splice(0..2, [Noisy("splice-new")]);
        drop(splice.next());
        marker("vec splice next");
    }
    marker("vec splice dropped");
    {
        let mut values = vec![Noisy("drain-a"), Noisy("drain-b"), Noisy("drain-c")];
        let mut drain = values.drain(..);
        drop(drain.next());
        marker("vec drain next");
    }
    marker("vec drain dropped");

    let mut deque = VecDeque::from([Noisy("deque-clear-a"), Noisy("deque-clear-b")]);
    deque.clear();
    marker("deque clear");
    let mut deque = VecDeque::from([Noisy("deque-keep"), Noisy("deque-truncate")]);
    deque.truncate(1);
    marker("deque truncate");
    let mut deque = VecDeque::from([Noisy("deque-retain-a"), Noisy("deque-retain-b")]);
    deque.retain(|value| value.0.ends_with('b'));
    marker("deque retain");
    {
        let mut deque = VecDeque::from([Noisy("deque-drain-a"), Noisy("deque-drain-b")]);
        let mut drain = deque.drain(..);
        drop(drain.next());
        marker("deque drain next");
    }
    marker("deque drain dropped");

    let mut map = HashMap::new();
    map.insert(Noisy("hash-key"), Noisy("hash-old"));
    map.extend([(Noisy("hash-key"), Noisy("hash-new"))]);
    marker("hash extend");
    map.clear();
    marker("hash clear");
    let mut map = HashMap::new();
    map.insert(Noisy("hash-retain-a"), Noisy("hash-retain-value-a"));
    map.retain(|key, _value| key.0.ends_with('z'));
    marker("hash retain");
    let mut map = BTreeMap::new();
    map.insert(Noisy("btree-key-a"), Noisy("btree-value-a"));
    map.insert(Noisy("btree-key-b"), Noisy("btree-value-b"));
    map.retain(|key, _value| key.0.ends_with('b'));
    marker("btree retain");
    map.extend([(Noisy("btree-key-b"), Noisy("btree-value-new"))]);
    marker("btree extend");
    let mut other = BTreeMap::new();
    other.insert(Noisy("btree-key-b"), Noisy("btree-append"));
    map.append(&mut other);
    marker("btree append");
    let mut values_only = BTreeMap::new();
    values_only.insert("plain-key", Noisy("btree-value-only"));
    values_only.clear();
    marker("btree value glue");
    let mut keys_only = BTreeMap::new();
    keys_only.insert(Noisy("btree-key-only"), 1);
    keys_only.clear();
    marker("btree key glue");

    let mut hash_set = std::collections::HashSet::new();
    hash_set.insert(Noisy("hash-set-same"));
    hash_set.extend([Noisy("hash-set-same")]);
    marker("hash set extend");
    hash_set.clear();
    marker("hash set clear");

    let mut set = BTreeSet::new();
    set.insert(Noisy("set-same"));
    set.insert(Noisy("set-same"));
    marker("set insert");
    set.extend([Noisy("set-same"), Noisy("set-other")]);
    marker("set extend");
    set.retain(|value| value.0.ends_with("other"));
    marker("set retain");
    set.clear();
    marker("set clear");
    let mut left = BTreeSet::from([Noisy("set-append-same")]);
    let mut right = BTreeSet::from([Noisy("set-append-same")]);
    left.append(&mut right);
    marker("set append");

    let mut heap = BinaryHeap::from([Noisy("heap-a"), Noisy("heap-b")]);
    heap.retain(|value| value.0.ends_with('b'));
    marker("heap retain");
    heap.clear();
    marker("heap clear");
    {
        let mut heap = BinaryHeap::from([Noisy("heap-drain-a"), Noisy("heap-drain-b")]);
        let mut drain = heap.drain();
        drop(drain.next());
        marker("heap drain next");
    }
    marker("heap drain dropped");

    let mut option = Some(Noisy("option-old"));
    let _held = option.insert(Noisy("option-new"));
    marker("option insert");
    drop(option);
    let mut option = Some(Noisy("option-replace-old"));
    drop(option.replace(Noisy("option-replace-new")));
    marker("option replace");
    drop(option.take());
    marker("option take");

    let mut left = Noisy("mem-left");
    let mut right = Noisy("mem-right");
    std::mem::swap(&mut left, &mut right);
    drop(std::mem::replace(&mut left, Noisy("mem-replacement")));
    marker("mem moves");

    {
        let mut iterator = vec![Noisy("iter-a"), Noisy("iter-b"), Noisy("iter-c")].into_iter();
        drop(iterator.next());
        marker("iterator partial");
    }
    marker("iterator dropped");
    {
        let mut iterator = vec![Noisy("skip-a"), Noisy("skip-b"), Noisy("skip-c")]
            .into_iter()
            .skip(2);
        drop(iterator.next());
        marker("skip next");
    }
    marker("skip dropped");
    {
        let mut iterator = vec![Noisy("filter-a"), Noisy("filter-b"), Noisy("filter-c")]
            .into_iter()
            .filter(|value| value.0.ends_with('b'));
        drop(iterator.next());
        marker("filter next");
    }
    marker("filter dropped");
    {
        let mut iterator = vec![Noisy("take-a"), Noisy("take-b"), Noisy("take-c")]
            .into_iter()
            .take(1);
        drop(iterator.next());
        marker("take next");
    }
    marker("take dropped");

    let shared = Rc::new(7);
    let mut counts = vec![shared.clone(), shared.clone(), shared.clone()];
    println!("rc before {}", Rc::strong_count(&shared));
    counts.truncate(1);
    println!("rc after {}", Rc::strong_count(&shared));
}
