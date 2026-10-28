// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl IndexPath {
    /// `Foundation.IndexPath.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.IndexPath.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.IndexPath.index(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(before:)"))]
    pub fn index_before(&self, i: isize) -> isize {
        let _ = i;
        match self.absent {}
    }

    /// `Foundation.IndexPath.index(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(after:)"))]
    pub fn index_after(&self, i: isize) -> isize {
        let _ = i;
        match self.absent {}
    }

    /// `Foundation.IndexPath.compare(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:)"))]
    pub fn compare(&self, other: &IndexPath) -> ComparisonResult {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.IndexPath.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.IndexPath.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.IndexPath.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `Foundation.IndexSet`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.IndexSet"))]
pub struct IndexSet {
    pub(crate) absent: Absent,
}

impl Clone for IndexSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
