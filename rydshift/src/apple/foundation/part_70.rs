// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl IndexSet {
    /// `Foundation.IndexSet.init(integer:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(integer:)"))]
    pub fn with_integer(platform: Platform, integer: isize) -> IndexSet {
        let _ = integer;
        platform.never()
    }

    /// `Foundation.IndexSet.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> IndexSet {
        platform.never()
    }

    /// `Foundation.IndexSet.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count"))]
    pub fn count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.IndexSet.rangeView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rangeView"))]
    pub fn range_view(&self) -> IndexSetRangeView {
        match self.absent {}
    }

    /// `Foundation.IndexSet.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> IndexSetIndex {
        match self.absent {}
    }

    /// `Foundation.IndexSet.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> IndexSetIndex {
        match self.absent {}
    }

    /// `Foundation.IndexSet.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get(&self, index: &IndexSetIndex) -> isize {
        let _ = index;
        match self.absent {}
    }

    /// `Foundation.IndexSet.first`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "first"))]
    pub fn first(&self) -> Option<isize> {
        match self.absent {}
    }

    /// `Foundation.IndexSet.last`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "last"))]
    pub fn last(&self) -> Option<isize> {
        match self.absent {}
    }

    /// `Foundation.IndexSet.integerGreaterThan(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "integerGreaterThan(_:)"))]
    pub fn integer_greater_than(&self, integer: isize) -> Option<isize> {
        let _ = integer;
        match self.absent {}
    }
}

impl IndexSet {
    /// `Foundation.IndexSet.integerLessThan(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "integerLessThan(_:)"))]
    pub fn integer_less_than(&self, integer: isize) -> Option<isize> {
        let _ = integer;
        match self.absent {}
    }

    /// `Foundation.IndexSet.integerGreaterThanOrEqualTo(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "integerGreaterThanOrEqualTo(_:)")
    )]
    pub fn integer_greater_than_or_equal_to(&self, integer: isize) -> Option<isize> {
        let _ = integer;
        match self.absent {}
    }

    /// `Foundation.IndexSet.integerLessThanOrEqualTo(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "integerLessThanOrEqualTo(_:)")
    )]
    pub fn integer_less_than_or_equal_to(&self, integer: isize) -> Option<isize> {
        let _ = integer;
        match self.absent {}
    }

    /// `Foundation.IndexSet.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, integer: isize) -> bool {
        let _ = integer;
        match self.absent {}
    }

    /// `Foundation.IndexSet.contains(integersIn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(integersIn:)"))]
    pub fn contains_integers_in(&self, index_set: &IndexSet) -> bool {
        let _ = index_set;
        match self.absent {}
    }

    /// `Foundation.IndexSet.index(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(after:)"))]
    pub fn index_after(&self, i: &IndexSetIndex) -> IndexSetIndex {
        let _ = i;
        match self.absent {}
    }

    /// `Foundation.IndexSet.index(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(before:)"))]
    pub fn index_before(&self, i: &IndexSetIndex) -> IndexSetIndex {
        let _ = i;
        match self.absent {}
    }

    /// `Foundation.IndexSet.formUnion(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formUnion(_:)"))]
    pub fn form_union(&mut self, other: &IndexSet) {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.IndexSet.union(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "union(_:)"))]
    pub fn union_(&self, other: &IndexSet) -> IndexSet {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.IndexSet.symmetricDifference(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "symmetricDifference(_:)"))]
    pub fn symmetric_difference(&self, other: &IndexSet) -> IndexSet {
        let _ = other;
        match self.absent {}
    }
}

impl IndexSet {
    /// `Foundation.IndexSet.formSymmetricDifference(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formSymmetricDifference(_:)"))]
    pub fn form_symmetric_difference(&mut self, other: &IndexSet) {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.IndexSet.intersection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersection(_:)"))]
    pub fn intersection(&self, other: &IndexSet) -> IndexSet {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.IndexSet.formIntersection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formIntersection(_:)"))]
    pub fn form_intersection(&mut self, other: &IndexSet) {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.IndexSet.update(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "update(with:)"))]
    pub fn update(&mut self, integer: isize) -> Option<isize> {
        let _ = integer;
        match self.absent {}
    }

    /// `Foundation.IndexSet.remove(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(_:)"))]
    pub fn remove(&mut self, integer: isize) -> Option<isize> {
        let _ = integer;
        match self.absent {}
    }

    /// `Foundation.IndexSet.removeAll()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAll()"))]
    pub fn remove_all(&mut self) {
        match self.absent {}
    }

    /// `Foundation.IndexSet.isEmpty`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEmpty"))]
    pub fn is_empty(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.IndexSet.shift(startingAt:by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "shift(startingAt:by:)"))]
    pub fn shift(&mut self, integer: isize, delta: isize) {
        let _ = (integer, delta);
        match self.absent {}
    }

    /// `Foundation.IndexSet.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.IndexSet.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }
}

impl IndexSet {
    /// `Foundation.IndexSet.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}
