// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsIndexSet {
    /// `Foundation.NSIndexSet.indexLessThanIndex(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexLessThanIndex(_:)"))]
    pub fn index_less_than_index(&self, value: isize) -> isize {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSIndexSet.indexGreaterThanOrEqual(to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexGreaterThanOrEqual(to:)")
    )]
    pub fn index_greater_than_or_equal(&self, value: isize) -> isize {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSIndexSet.indexLessThanOrEqual(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexLessThanOrEqual(to:)"))]
    pub fn index_less_than_or_equal(&self, value: isize) -> isize {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSIndexSet.countOfIndexes(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "countOfIndexes(in:)"))]
    pub fn count_of_indexes(&self, range: NsRange) -> isize {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSIndexSet.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains_isize(&self, value: isize) -> bool {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSIndexSet.contains(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(in:)"))]
    pub fn contains_in(&self, range: NsRange) -> bool {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSIndexSet.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains_index_set(&self, index_set: &IndexSet) -> bool {
        let _ = index_set;
        match self.absent {}
    }

    /// `Foundation.NSIndexSet.intersects(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersects(in:)"))]
    pub fn intersects(&self, range: NsRange) -> bool {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSIndexSet.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsIndexSet> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSIndexSet.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsIndexSet {
        platform.never()
    }
}

/// `Foundation.NSIndexSetIterator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSIndexSetIterator")
)]
pub struct NsIndexSetIterator {
    absent: Absent,
}

impl Clone for NsIndexSetIterator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsIndexSetIterator {
    /// `Foundation.NSIndexSetIterator.next()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "next()"))]
    pub fn next_(&mut self) -> Option<isize> {
        match self.absent {}
    }
}

/// `Foundation.NSIndexSpecifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSIndexSpecifier",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsIndexSpecifier {
    absent: Absent,
}

impl Clone for NsIndexSpecifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsIndexSpecifier {
    /// The value as a `Foundation.NSScriptObjectSpecifier`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_script_object_specifier(&self) -> NsScriptObjectSpecifier {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSIndexSpecifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsIndexSpecifier> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsIndexSpecifier) -> bool {
        let _ = other;
        match self.absent {}
    }
}
