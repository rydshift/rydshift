use std::cell::Cell;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, LinkedList, VecDeque};
use std::hash::{BuildHasher, Hash, Hasher, RandomState};
use std::io;
use std::ops::Bound;

thread_local! {
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
    static TARGET: Cell<u8> = const { Cell::new(0) };
}

#[derive(Eq)]
struct OracleValue(u8);

impl Hash for OracleValue {
    fn hash<State: Hasher>(&self, state: &mut State) {
        0_u8.hash(state);
    }
}

impl Clone for OracleValue {
    #[track_caller]
    fn clone(&self) -> Self {
        trip(self.0);
        Self(self.0)
    }
}

/// A value whose `clone_from` is its own and tracks its caller, which trips.
struct CloneFromValue(u8);

impl Clone for CloneFromValue {
    fn clone(&self) -> Self {
        Self(self.0)
    }

    #[track_caller]
    fn clone_from(&mut self, source: &Self) {
        trip(source.0);
        self.0 = source.0;
    }
}

impl PartialEq for OracleValue {
    #[track_caller]
    fn eq(&self, other: &Self) -> bool {
        trip(self.0);
        self.0 == other.0
    }
}

impl PartialOrd for OracleValue {
    #[track_caller]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }

    #[track_caller]
    fn lt(&self, other: &Self) -> bool {
        trip(self.0);
        self.0 < other.0
    }

    #[track_caller]
    fn le(&self, other: &Self) -> bool {
        trip(self.0);
        self.0 <= other.0
    }

    #[track_caller]
    fn gt(&self, other: &Self) -> bool {
        trip(self.0);
        self.0 > other.0
    }

    #[track_caller]
    fn ge(&self, other: &Self) -> bool {
        trip(self.0);
        self.0 >= other.0
    }
}

// `partial_cmp` reaches here, which is where it trips.
impl Ord for OracleValue {
    #[track_caller]
    fn cmp(&self, other: &Self) -> Ordering {
        trip(self.0);
        self.0.cmp(&other.0)
    }
}

struct OracleState {
    marker: OracleValue,
    state: RandomState,
}

impl Clone for OracleState {
    #[track_caller]
    fn clone(&self) -> Self {
        Self {
            marker: self.marker.clone(),
            state: self.state.clone(),
        }
    }
}

/// A hasher's state whose `clone_from` is its own and tracks its caller, which trips.
struct CloneFromState {
    marker: CloneFromValue,
    state: RandomState,
}

impl Clone for CloneFromState {
    fn clone(&self) -> Self {
        Self {
            marker: self.marker.clone(),
            state: self.state.clone(),
        }
    }

    #[track_caller]
    fn clone_from(&mut self, source: &Self) {
        self.marker.clone_from(&source.marker);
    }
}

impl BuildHasher for CloneFromState {
    type Hasher = <RandomState as BuildHasher>::Hasher;

    fn build_hasher(&self) -> Self::Hasher {
        self.state.build_hasher()
    }
}

impl BuildHasher for OracleState {
    type Hasher = <RandomState as BuildHasher>::Hasher;

    fn build_hasher(&self) -> Self::Hasher {
        self.state.build_hasher()
    }
}

struct Active;

impl Drop for Active {
    fn drop(&mut self) {
        ACTIVE.set(false);
    }
}

/// Panics at the location the probe's tracked method was called from: a closure between would
/// report its own.
#[track_caller]
fn trip(value: u8) {
    assert!(
        !(ACTIVE.get() && TARGET.get() == value),
        "location oracle probe"
    );
}

fn panicking(target: u8, operation: impl FnOnce()) {
    TARGET.set(target);
    ACTIVE.set(true);
    let _active = Active;
    operation();
}

/// The oracle field of a collections site.
pub(super) fn field(name: &str) -> Option<&'static str> {
    match name {
        "capacityOverflow" => Some("collections.capacityOverflow"),
        "hashTableCapacityOverflow" => Some("collections.hashTableCapacityOverflow"),
        "btreeRangeEqualExcluded" => Some("collections.btreeRangeEqualExcluded"),
        "btreeRangeReversed" => Some("collections.btreeRangeReversed"),
        "btreeMapMergeUnreachable" => Some("collections.btreeMapMergeUnreachable"),
        "btreeRangeEqualCompare" => Some("collections.btreeRangeEqualCompare"),
        "btreeRangeGreaterCompare" => Some("collections.btreeRangeGreaterCompare"),
        "btreeExtractIfEndLe" => Some("collections.btreeExtractIfEndLe"),
        "btreeExtractIfEndLt" => Some("collections.btreeExtractIfEndLt"),
        "binaryHeapSiftUpLe" => Some("collections.binaryHeapSiftUpLe"),
        "binaryHeapSiftDownChildrenLe" => Some("collections.binaryHeapSiftDownChildrenLe"),
        "binaryHeapSiftDownElementGe" => Some("collections.binaryHeapSiftDownElementGe"),
        "binaryHeapSiftDownLastLt" => Some("collections.binaryHeapSiftDownLastLt"),
        "binaryHeapSiftDownToBottomChildrenLe" => {
            Some("collections.binaryHeapSiftDownToBottomChildrenLe")
        }
        "btreeMapEqElement" => Some("collections.btreeMapEqElement"),
        "btreeMapPartialCmpKey" => Some("collections.btreeMapPartialCmpKey"),
        "btreeMapPartialCmpValue" => Some("collections.btreeMapPartialCmpValue"),
        "btreeMapCloneLeafKey" => Some("collections.btreeMapCloneLeafKey"),
        "btreeMapCloneLeafValue" => Some("collections.btreeMapCloneLeafValue"),
        "btreeMapCloneInternalKey" => Some("collections.btreeMapCloneInternalKey"),
        "btreeMapCloneInternalValue" => Some("collections.btreeMapCloneInternalValue"),
        "btreeSetFromIterLt" => Some("collections.btreeSetFromIterLt"),
        "btreeSetGetOrInsertWithEq" => Some("collections.btreeSetGetOrInsertWithEq"),
        "hashMapEquivalentKey" => Some("collections.hashMapEquivalentKey"),
        "hashMapDisjointDuplicate" => Some("collections.hashMapDisjointDuplicate"),
        "hashMapEqValue" => Some("collections.hashMapEqValue"),
        "hashMapCloneState" => Some("collections.hashMapCloneState"),
        "hashMapCloneFromState" => Some("collections.hashMapCloneFromState"),
        "hashMapCloneEntry" => Some("collections.hashMapCloneEntry"),
        "vecDequeContainsElement" => Some("collections.vecDequeContainsElement"),
        "linkedListContainsElement" => Some("collections.linkedListContainsElement"),
        "linkedListCloneFromElement" => Some("collections.linkedListCloneFromElement"),
        "linkedListSplitOff" => Some("collections.linkedListSplitOff"),
        "linkedListRemove" => Some("collections.linkedListRemove"),
        "vecDequeEqSlice" => Some("collections.vecDequeEqSlice"),
        "clonedIteratorElement" => Some("collections.clonedIteratorElement"),
        "vecExtendWithClone" => Some("collections.vecExtendWithClone"),
        "vecDedupEq" => Some("collections.vecDedupEq"),
        "vecDedupByKeyEq" => Some("collections.vecDedupByKeyEq"),
        "vecCloneElement" => Some("collections.vecCloneElement"),
        "vecSwapRemove" => Some("collections.vecSwapRemove"),
        "vecDequeSplitOff" => Some("collections.vecDequeSplitOff"),
        "vecDequeRotateLeft" => Some("collections.vecDequeRotateLeft"),
        "vecDequeRotateRight" => Some("collections.vecDequeRotateRight"),
        "vecDrainRange" => Some("collections.vecDrainRange"),
        "vecExtractIfRange" => Some("collections.vecExtractIfRange"),
        "btreeSetRangeEqualExcluded" => Some("collections.btreeSetRangeEqualExcluded"),
        "btreeSetRangeReversed" => Some("collections.btreeSetRangeReversed"),
        "vecDequeDrainRange" => Some("collections.vecDequeDrainRange"),
        "vecDequeReserve" => Some("collections.vecDequeReserve"),
        "vecDequeReserveExact" => Some("collections.vecDequeReserveExact"),
        "vecDequeSwapFirst" => Some("collections.vecDequeSwapFirst"),
        "vecDequeSwapSecond" => Some("collections.vecDequeSwapSecond"),
        "vecDequeInsert" => Some("collections.vecDequeInsert"),
        "vecDequeSliceRanges" => Some("collections.vecDequeSliceRanges"),
        _ => None,
    }
}

/// Records the tracked-trait calls made inside collection algorithms.
pub(super) fn record() -> io::Result<()> {
    // A merge whose keys' order says the first key it merges is past the one its cursor rests on.
    super::record_caught("btreeMapMergeUnreachable", || {
        let mut map = BTreeMap::from([(AlwaysLess, 0_u8)]);
        map.merge(BTreeMap::from([(AlwaysLess, 1_u8)]), |_, kept, _| kept);
    })?;
    super::record_caught("btreeRangeEqualCompare", || {
        let map = BTreeMap::from([(OracleValue(0), ())]);
        panicking(1, || {
            let _range = map.range((
                Bound::Excluded(&OracleValue(1)),
                Bound::Excluded(&OracleValue(1)),
            ));
        });
    })?;
    super::record_caught("btreeRangeGreaterCompare", || {
        let map = BTreeMap::from([(OracleValue(0), ())]);
        panicking(2, || {
            let _range = map.range((
                Bound::Included(&OracleValue(2)),
                Bound::Included(&OracleValue(1)),
            ));
        });
    })?;
    // An `extract_if` over a range checks each key against the range's end as it steps.
    super::record_caught("btreeExtractIfEndLe", || {
        let mut map = BTreeMap::from([(OracleValue(0), ())]);
        panicking(0, || {
            let _taken = map.extract_if(..=OracleValue(1), |_, ()| true).next();
        });
    })?;
    super::record_caught("btreeExtractIfEndLt", || {
        let mut map = BTreeMap::from([(OracleValue(0), ())]);
        panicking(0, || {
            let _taken = map.extract_if(..OracleValue(1), |_, ()| true).next();
        });
    })?;
    super::record_caught("binaryHeapSiftUpLe", || {
        let mut heap = BinaryHeap::from([OracleValue(2)]);
        panicking(1, || heap.push(OracleValue(1)));
    })?;
    super::record_caught("binaryHeapSiftDownChildrenLe", || {
        panicking(3, || {
            let _heap = BinaryHeap::from([OracleValue(4), OracleValue(3), OracleValue(1)]);
        });
    })?;
    super::record_caught("binaryHeapSiftDownElementGe", || {
        panicking(4, || {
            let _heap = BinaryHeap::from([
                OracleValue(4),
                OracleValue(3),
                OracleValue(2),
                OracleValue(1),
            ]);
        });
    })?;
    super::record_caught("binaryHeapSiftDownLastLt", || {
        panicking(2, || {
            let _heap = BinaryHeap::from([OracleValue(2), OracleValue(1)]);
        });
    })?;
    super::record_caught("binaryHeapSiftDownToBottomChildrenLe", || {
        let mut heap = BinaryHeap::from([
            OracleValue(4),
            OracleValue(3),
            OracleValue(2),
            OracleValue(1),
        ]);
        panicking(3, || {
            let _value = heap.pop();
        });
    })?;
    super::record_caught("btreeMapEqElement", || {
        let left = BTreeMap::from([(0_u8, OracleValue(1))]);
        let right = BTreeMap::from([(0_u8, OracleValue(1))]);
        panicking(1, || {
            let _equal = left == right;
        });
    })?;
    super::record_caught("btreeMapPartialCmpKey", || {
        let left = BTreeMap::from([(OracleValue(1), 0_u8)]);
        let right = BTreeMap::from([(OracleValue(1), 0_u8)]);
        panicking(1, || {
            let _ordering = left.partial_cmp(&right);
        });
    })?;
    super::record_caught("btreeMapPartialCmpValue", || {
        let left = BTreeMap::from([(0_u8, OracleValue(1))]);
        let right = BTreeMap::from([(0_u8, OracleValue(1))]);
        panicking(1, || {
            let _ordering = left.partial_cmp(&right);
        });
    })?;
    btree_clone_cases()?;
    super::record_caught("btreeSetFromIterLt", || {
        panicking(1, || {
            let _set: BTreeSet<_> = [OracleValue(2), OracleValue(1)].into_iter().collect();
        });
    })?;
    super::record_caught("btreeSetGetOrInsertWithEq", || {
        let mut set = BTreeSet::new();
        panicking(1, || {
            let _value = set.get_or_insert_with(&OracleValue(1), |_| OracleValue(1));
        });
    })?;
    super::record_caught("hashMapEquivalentKey", || {
        let map = HashMap::from([(OracleValue(1), 0_u8)]);
        panicking(1, || {
            let _value = map.get(&OracleValue(1));
        });
    })?;
    super::record_caught("hashMapDisjointDuplicate", || {
        let mut map = HashMap::from([(1, 0_u8)]);
        let _values = map.get_disjoint_mut([&1, &1]);
    })?;
    super::record_caught("hashMapEqValue", || {
        let left = HashMap::from([(0_u8, OracleValue(1))]);
        let right = HashMap::from([(0_u8, OracleValue(1))]);
        panicking(1, || {
            let _equal = left == right;
        });
    })?;
    super::record_caught("hashMapCloneState", || {
        let map = HashMap::<u8, u8, OracleState>::with_hasher(OracleState {
            marker: OracleValue(1),
            state: RandomState::new(),
        });
        panicking(1, || {
            let _cloned = map.clone();
        });
    })?;
    super::record_caught("hashMapCloneFromState", || {
        let mut map = HashMap::<u8, u8, CloneFromState>::with_hasher(CloneFromState {
            marker: CloneFromValue(0),
            state: RandomState::new(),
        });
        let source = HashMap::<u8, u8, CloneFromState>::with_hasher(CloneFromState {
            marker: CloneFromValue(1),
            state: RandomState::new(),
        });
        panicking(1, || map.clone_from(&source));
    })?;
    super::record_caught("hashMapCloneEntry", || {
        let map = HashMap::from([(0_u8, OracleValue(1))]);
        panicking(1, || {
            let _cloned = map.clone();
        });
    })?;
    super::record_caught("vecDequeContainsElement", || {
        let deque = VecDeque::from([OracleValue(1)]);
        panicking(1, || {
            let _contains = deque.contains(&OracleValue(1));
        });
    })?;
    super::record_caught("linkedListContainsElement", || {
        let list = LinkedList::from([OracleValue(1)]);
        panicking(1, || {
            let _contains = list.contains(&OracleValue(1));
        });
    })?;
    super::record_caught("linkedListCloneFromElement", || {
        let mut target = LinkedList::from([CloneFromValue(0)]);
        let source = LinkedList::from([CloneFromValue(1)]);
        panicking(1, || target.clone_from(&source));
    })?;
    super::record_caught("linkedListSplitOff", || {
        let mut list = LinkedList::from([0_u8]);
        let _split = list.split_off(std::hint::black_box(2));
    })?;
    super::record_caught("linkedListRemove", || {
        let mut list = LinkedList::from([0_u8]);
        let _removed = list.remove(std::hint::black_box(1));
    })?;
    super::record_caught("vecDequeEqSlice", || {
        let left = VecDeque::from([OracleValue(1)]);
        let right = VecDeque::from([OracleValue(1)]);
        panicking(1, || {
            let _equal = left == right;
        });
    })?;
    super::record_caught("clonedIteratorElement", || {
        let values = [OracleValue(1)];
        panicking(1, || {
            let mut cloned = values.iter().cloned();
            let _cloned = cloned.next();
        });
    })?;
    super::record_caught("vecExtendWithClone", || {
        panicking(1, || {
            let _values = vec![OracleValue(1); 2];
        });
    })?;
    super::record_caught("vecDedupEq", || {
        let mut values = vec![OracleValue(1), OracleValue(1)];
        panicking(1, || values.dedup());
    })?;
    super::record_caught("vecDedupByKeyEq", || {
        let mut values = vec![1_u8, 1_u8];
        panicking(1, || values.dedup_by_key(|value| OracleValue(*value)));
    })?;
    Ok(())
}

fn btree_clone_cases() -> io::Result<()> {
    super::record_caught("btreeMapCloneLeafKey", || {
        let map = BTreeMap::from([(OracleValue(1), 0_u8)]);
        panicking(1, || {
            let _cloned = map.clone();
        });
    })?;
    super::record_caught("btreeMapCloneLeafValue", || {
        let map = BTreeMap::from([(0_u8, OracleValue(1))]);
        panicking(1, || {
            let _cloned = map.clone();
        });
    })?;
    super::record_caught("btreeMapCloneInternalKey", || {
        let map: BTreeMap<_, _> = (0_u8..20).map(|value| (OracleValue(value), 0_u8)).collect();
        panicking(5, || {
            let _cloned = map.clone();
        });
    })?;
    super::record_caught("btreeMapCloneInternalValue", || {
        let map: BTreeMap<_, _> = (0_u8..20)
            .map(|value| (value, OracleValue(value)))
            .collect();
        panicking(5, || {
            let _cloned = map.clone();
        });
    })?;
    Ok(())
}

/// Where a request for more room than `usize` holds overflows its capacity, and where a sort
/// meets answers no order gives.
pub(super) fn record_capacities() -> io::Result<()> {
    super::record(
        "capacityOverflow",
        super::caught_location(|| {
            let _vector = Vec::<u8>::with_capacity(usize::MAX);
        }),
    )?;
    super::record(
        "sliceRepeatCapacityOverflow",
        super::caught_location(|| {
            let _repeated = b"0123456789abcdef".repeat(usize::MAX);
        }),
    )?;
    super::record(
        "hashTableCapacityOverflow",
        super::caught_location(|| {
            let _map = HashMap::<u8, u8>::with_capacity(usize::MAX);
        }),
    )?;
    super::record(
        "sortOrderViolation",
        super::caught_location(|| {
            // Answers that no order gives, which the merge of Rust's small sort detects.
            let mut values: Vec<u64> = (0..32_u64)
                .map(|index| index.wrapping_mul(2_654_435_761) % 97)
                .collect();
            let mut state = 0_u64;
            values.sort_by(|_, _| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                if state >> 63 == 0 {
                    Ordering::Less
                } else {
                    Ordering::Greater
                }
            });
        }),
    )?;
    Ok(())
}

/// A key less than every other, itself included, whose order no search can trust.
#[derive(PartialEq, Eq)]
struct AlwaysLess;

impl PartialOrd for AlwaysLess {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for AlwaysLess {
    fn cmp(&self, _other: &Self) -> std::cmp::Ordering {
        std::cmp::Ordering::Less
    }
}
