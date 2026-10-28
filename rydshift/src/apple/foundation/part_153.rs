// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsIndexPath {
    /// `Foundation.NSIndexPath.init(index:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(index:)"))]
    pub fn with_index(platform: Platform, index: isize) -> NsIndexPath {
        let _ = index;
        platform.never()
    }

    /// `Foundation.NSIndexPath.adding(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "adding(_:)"))]
    pub fn adding(&self, index: isize) -> IndexPath {
        let _ = index;
        match self.absent {}
    }

    /// `Foundation.NSIndexPath.removingLastIndex()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removingLastIndex()"))]
    pub fn removing_last_index(&self) -> IndexPath {
        match self.absent {}
    }

    /// `Foundation.NSIndexPath.index(atPosition:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(atPosition:)"))]
    pub fn index_(&self, position: isize) -> isize {
        let _ = position;
        match self.absent {}
    }

    /// `Foundation.NSIndexPath.length`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length"))]
    pub fn length(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSIndexPath.compare(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:)"))]
    pub fn compare(&self, other_object: &IndexPath) -> ComparisonResult {
        let _ = other_object;
        match self.absent {}
    }

    /// `Foundation.NSIndexPath.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsIndexPath> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSIndexPath.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsIndexPath {
        platform.never()
    }

    /// `Foundation.NSIndexPath.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSIndexPath.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSIndexSet`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSIndexSet"))]
pub struct NsIndexSet {
    pub(crate) absent: Absent,
}

impl Clone for NsIndexSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsIndexSet {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSIndexSet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsIndexSet> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsIndexSet) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsIndexSet {
    /// `Foundation.NSIndexSet.makeIterator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeIterator()"))]
    pub fn make_iterator(&self) -> NsIndexSetIterator {
        match self.absent {}
    }

    /// `Foundation.NSIndexSet.underestimatedCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "underestimatedCount"))]
    pub fn underestimated_count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSIndexSet.init(indexesIn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(indexesIn:)"))]
    pub fn with_indexes_in(platform: Platform, range: NsRange) -> NsIndexSet {
        let _ = range;
        platform.never()
    }

    /// `Foundation.NSIndexSet.init(indexSet:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(indexSet:)"))]
    pub fn with_index_set(platform: Platform, index_set: &IndexSet) -> NsIndexSet {
        let _ = index_set;
        platform.never()
    }

    /// `Foundation.NSIndexSet.init(index:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(index:)"))]
    pub fn with_index(platform: Platform, value: isize) -> NsIndexSet {
        let _ = value;
        platform.never()
    }

    /// `Foundation.NSIndexSet.isEqual(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(to:)"))]
    pub fn is_equal(&self, index_set: &IndexSet) -> bool {
        let _ = index_set;
        match self.absent {}
    }

    /// `Foundation.NSIndexSet.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count"))]
    pub fn count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSIndexSet.firstIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstIndex"))]
    pub fn first_index(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSIndexSet.lastIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lastIndex"))]
    pub fn last_index(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSIndexSet.indexGreaterThanIndex(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexGreaterThanIndex(_:)"))]
    pub fn index_greater_than_index(&self, value: isize) -> isize {
        let _ = value;
        match self.absent {}
    }
}
