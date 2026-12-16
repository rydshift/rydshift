/// The oracle field of a slices site.
pub(super) fn field(name: &str) -> Option<&'static str> {
    match name {
        "sliceRepeatCapacityOverflow" => Some("slices.repeatCapacityOverflow"),
        "sortOrderViolation" => Some("slices.sortOrderViolation"),
        "sliceRotateLeft" => Some("slices.rotateLeft"),
        "arrayCloneElement" => Some("slices.arrayCloneElement"),
        "arrayIntoIterCloneElement" => Some("slices.arrayIntoIterCloneElement"),
        "sliceNeElement" => Some("slices.sliceNeElement"),
        "sliceContainsCompare" => Some("slices.sliceContainsCompare"),
        "slicePartialCompareElement" => Some("slices.slicePartialCompareElement"),
        "sliceIsSortedCompare" => Some("slices.sliceIsSortedCompare"),
        "sliceExtendFromSliceClone" => Some("slices.sliceExtendFromSliceClone"),
        "sliceFillCloneFrom" => Some("slices.sliceFillCloneFrom"),
        "sliceCloneIntoElement" => Some("slices.sliceCloneIntoElement"),
        "sliceJoinSeparatorClone" => Some("slices.sliceJoinSeparatorClone"),
        "sliceSortCompare" => Some("slices.sliceSortCompare"),
        "sliceSortByKeyCompare" => Some("slices.sliceSortByKeyCompare"),
        "sliceSortByCachedKeyCompare" => Some("slices.sliceSortByCachedKeyCompare"),
        "sliceSortUnstableCompare" => Some("slices.sliceSortUnstableCompare"),
        "sliceSortUnstableByKeyCompare" => Some("slices.sliceSortUnstableByKeyCompare"),
        "sliceSelectNthUnstableCompare" => Some("slices.sliceSelectNthUnstableCompare"),
        "sliceSelectNthUnstableByKeyCompare" => Some("slices.sliceSelectNthUnstableByKeyCompare"),
        "selectNthUnstableIndex" => Some("slices.selectNthUnstableIndex"),
        _ => None,
    }
}

pub(super) fn array_clone_element() {
    let values = [std::cell::RefCell::new(0_u8)];
    let _borrow = values.first().map(std::cell::RefCell::borrow_mut);
    let _cloned = values.clone();
}

pub(super) fn array_into_iter_clone_element() {
    let iterator = [std::cell::RefCell::new(0_u8)].into_iter();
    let _borrow = iterator
        .as_slice()
        .first()
        .map(std::cell::RefCell::borrow_mut);
    let _cloned = iterator.clone();
}

struct SliceEqProbe(std::cell::RefCell<u8>);

impl PartialEq for SliceEqProbe {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }

    #[expect(
        clippy::partialeq_ne_impl,
        reason = "the oracle locates a tracked override of PartialEq::ne"
    )]
    #[track_caller]
    fn ne(&self, other: &Self) -> bool {
        let _borrow = self.0.borrow_mut();
        self.0 != other.0
    }
}

pub(super) fn slice_ne_element() {
    let values = [SliceEqProbe(std::cell::RefCell::new(0_u8))];
    let other = [SliceEqProbe(std::cell::RefCell::new(0_u8))];
    let _borrow = values.first().map(|value| value.0.borrow_mut());
    let _equal = values.as_slice() == other.as_slice();
}

pub(super) fn slice_contains_compare() {
    let values = [std::cell::RefCell::new(0_u8), std::cell::RefCell::new(1_u8)];
    let needle = std::cell::RefCell::new(1_u8);
    let _borrow = values.first().map(std::cell::RefCell::borrow_mut);
    let _contains = values.contains(&needle);
}

pub(super) fn slice_partial_compare_element() {
    let values = [std::cell::RefCell::new(0_u8)];
    let other = [std::cell::RefCell::new(0_u8)];
    let _borrow = values.first().map(std::cell::RefCell::borrow_mut);
    let _ordering = values.as_slice().partial_cmp(other.as_slice());
}

pub(super) fn slice_is_sorted_compare() {
    let values = [std::cell::RefCell::new(0_u8), std::cell::RefCell::new(1_u8)];
    let _borrow = values.first().map(std::cell::RefCell::borrow_mut);
    let _sorted = values.is_sorted();
}

pub(super) fn slice_extend_from_slice_clone() {
    let values = [std::cell::RefCell::new(0_u8)];
    let _borrow = values.first().map(std::cell::RefCell::borrow_mut);
    let mut cloned = Vec::new();
    cloned.extend_from_slice(&values);
}

struct SliceFillProbe(std::rc::Rc<std::cell::RefCell<u8>>);

impl Clone for SliceFillProbe {
    fn clone(&self) -> Self {
        Self(std::rc::Rc::new(std::cell::RefCell::new(*self.0.borrow())))
    }

    #[track_caller]
    fn clone_from(&mut self, source: &Self) {
        *self.0.borrow_mut() = *source.0.borrow();
    }
}

pub(super) fn slice_fill_clone_from() {
    let borrowed = std::rc::Rc::new(std::cell::RefCell::new(0_u8));
    let mut values = [
        SliceFillProbe(std::rc::Rc::clone(&borrowed)),
        SliceFillProbe(std::rc::Rc::new(std::cell::RefCell::new(1_u8))),
    ];
    let _borrow = borrowed.borrow_mut();
    values.fill(SliceFillProbe(std::rc::Rc::new(std::cell::RefCell::new(
        2_u8,
    ))));
}

pub(super) fn slice_clone_into_element() {
    let borrowed = std::rc::Rc::new(std::cell::RefCell::new(0_u8));
    let mut values = vec![SliceFillProbe(std::rc::Rc::clone(&borrowed))];
    let source = [SliceFillProbe(std::rc::Rc::new(std::cell::RefCell::new(
        1_u8,
    )))];
    let _borrow = borrowed.borrow_mut();
    source[..].clone_into(&mut values);
}

pub(super) fn slice_join_separator_clone() {
    let separator = std::cell::RefCell::new(0_u8);
    let _borrow = separator.borrow_mut();
    let parts: [Vec<std::cell::RefCell<u8>>; 2] = [Vec::new(), Vec::new()];
    let _joined = parts.join(&separator);
}

pub(super) fn slice_sort_compare() {
    let first = std::rc::Rc::new(std::cell::RefCell::new(1_u8));
    let _borrow = first.borrow_mut();
    let mut values = [
        std::rc::Rc::clone(&first),
        std::rc::Rc::new(std::cell::RefCell::new(0_u8)),
    ];
    values.sort();
}

pub(super) fn slice_sort_by_key_compare() {
    let first = std::rc::Rc::new(std::cell::RefCell::new(1_u8));
    let _borrow = first.borrow_mut();
    let mut values = [
        std::rc::Rc::clone(&first),
        std::rc::Rc::new(std::cell::RefCell::new(0_u8)),
    ];
    values.sort_by_key(std::rc::Rc::clone);
}

pub(super) fn slice_sort_by_cached_key_compare() {
    let first = std::rc::Rc::new(std::cell::RefCell::new(1_u8));
    let second = std::rc::Rc::new(std::cell::RefCell::new(0_u8));
    let _borrow = first.borrow_mut();
    let mut values = [std::rc::Rc::clone(&first), second];
    values.sort_by_cached_key(std::rc::Rc::clone);
}

pub(super) fn slice_sort_unstable_compare() {
    let first = std::rc::Rc::new(std::cell::RefCell::new(1_u8));
    let _borrow = first.borrow_mut();
    let mut values = [
        std::rc::Rc::clone(&first),
        std::rc::Rc::new(std::cell::RefCell::new(0_u8)),
    ];
    values.sort_unstable();
}

pub(super) fn slice_sort_unstable_by_key_compare() {
    let first = std::rc::Rc::new(std::cell::RefCell::new(1_u8));
    let _borrow = first.borrow_mut();
    let mut values = [
        std::rc::Rc::clone(&first),
        std::rc::Rc::new(std::cell::RefCell::new(0_u8)),
    ];
    values.sort_unstable_by_key(std::rc::Rc::clone);
}

pub(super) fn slice_select_nth_unstable_compare() {
    let first = std::rc::Rc::new(std::cell::RefCell::new(1_u8));
    let _borrow = first.borrow_mut();
    let mut values = [
        std::rc::Rc::clone(&first),
        std::rc::Rc::new(std::cell::RefCell::new(0_u8)),
    ];
    let _partition = values.select_nth_unstable(1);
}

pub(super) fn slice_select_nth_unstable_by_key_compare() {
    let first = std::rc::Rc::new(std::cell::RefCell::new(1_u8));
    let _borrow = first.borrow_mut();
    let mut values = [
        std::rc::Rc::clone(&first),
        std::rc::Rc::new(std::cell::RefCell::new(0_u8)),
    ];
    let _partition = values.select_nth_unstable_by_key(1, std::rc::Rc::clone);
}

pub(super) fn select_nth_unstable_index() {
    let mut values = [1_u8, 2];
    let _partition = values.select_nth_unstable(std::hint::black_box(2));
}
