// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMutableOrderedSet {
    /// `Foundation.NSMutableOrderedSet.minus(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "minus(_:)"))]
    pub fn minus(&self, other: &NsOrderedSet) {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.NSMutableOrderedSet.union(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "union(_:)"))]
    pub fn union_(&self, other: &NsOrderedSet) {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.NSMutableOrderedSet.sort(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sort(using:)"))]
    pub fn sort(&self, sort_descriptors: &[&NsSortDescriptor]) {
        let _ = sort_descriptors;
        match self.absent {}
    }

    /// `Foundation.NSMutableOrderedSet.init(object:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(object:)"))]
    pub fn with_object(platform: Platform, object: &NsObject) -> NsMutableOrderedSet {
        let _ = object;
        platform.never()
    }

    /// `Foundation.NSMutableOrderedSet.init(orderedSet:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(orderedSet:)"))]
    pub fn with_ordered_set(platform: Platform, set: &NsOrderedSet) -> NsMutableOrderedSet {
        let _ = set;
        platform.never()
    }

    /// `Foundation.NSMutableOrderedSet.init(orderedSet:copyItems:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(orderedSet:copyItems:)"))]
    pub fn with_ordered_set_copy_items(
        platform: Platform,
        set: &NsOrderedSet,
        flag: bool,
    ) -> NsMutableOrderedSet {
        let _ = (set, flag);
        platform.never()
    }

    /// `Foundation.NSMutableOrderedSet.init(orderedSet:range:copyItems:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(orderedSet:range:copyItems:)")
    )]
    pub fn with_ordered_set_range_copy_items(
        platform: Platform,
        set: &NsOrderedSet,
        range: NsRange,
        flag: bool,
    ) -> NsMutableOrderedSet {
        let _ = (set, range, flag);
        platform.never()
    }

    /// `Foundation.NSMutableOrderedSet.init(array:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(array:)"))]
    pub fn with_array(platform: Platform, array: &[&NsObject]) -> NsMutableOrderedSet {
        let _ = array;
        platform.never()
    }

    /// `Foundation.NSMutableOrderedSet.init(array:copyItems:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(array:copyItems:)"))]
    pub fn with_array_copy_items(
        platform: Platform,
        set: &[&NsObject],
        flag: bool,
    ) -> NsMutableOrderedSet {
        let _ = (set, flag);
        platform.never()
    }

    /// `Foundation.NSMutableOrderedSet.init(array:range:copyItems:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(array:range:copyItems:)"))]
    pub fn with_array_range_copy_items(
        platform: Platform,
        set: &[&NsObject],
        range: NsRange,
        flag: bool,
    ) -> NsMutableOrderedSet {
        let _ = (set, range, flag);
        platform.never()
    }
}

/// `Foundation.NSMutableSet`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSMutableSet"))]
pub struct NsMutableSet {
    pub(crate) absent: Absent,
}

impl Clone for NsMutableSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMutableSet {
    /// The value as a `Foundation.NSSet`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_set(&self) -> NsSet {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSMutableSet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMutableSet> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMutableSet) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMutableSet {
    /// `Foundation.NSMutableSet.filter(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "filter(using:)"))]
    pub fn filter(&self, predicate: &NsPredicate) {
        let _ = predicate;
        match self.absent {}
    }

    /// `Foundation.NSMutableSet.add(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "add(_:)"))]
    pub fn add_(&self, object: &NsObject) {
        let _ = object;
        match self.absent {}
    }

    /// `Foundation.NSMutableSet.remove(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(_:)"))]
    pub fn remove(&self, object: &NsObject) {
        let _ = object;
        match self.absent {}
    }

    /// `Foundation.NSMutableSet.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsMutableSet> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSMutableSet.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMutableSet {
        platform.never()
    }

    /// `Foundation.NSMutableSet.init(capacity:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(capacity:)"))]
    pub fn with_capacity(platform: Platform, num_items: isize) -> NsMutableSet {
        let _ = num_items;
        platform.never()
    }

    /// `Foundation.NSMutableSet.addObjects(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addObjects(from:)"))]
    pub fn add_objects(&self, array: &[&NsObject]) {
        let _ = array;
        match self.absent {}
    }

    /// `Foundation.NSMutableSet.removeAllObjects()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllObjects()"))]
    pub fn remove_all_objects(&self) {
        match self.absent {}
    }

    /// `Foundation.NSMutableSet.init(set:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(set:)"))]
    pub fn with_set(platform: Platform, an_set: &NsSet) -> NsMutableSet {
        let _ = an_set;
        platform.never()
    }

    /// `Foundation.NSMutableSet.init(object:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(object:)"))]
    pub fn with_object(platform: Platform, object: &NsObject) -> NsMutableSet {
        let _ = object;
        platform.never()
    }
}

impl NsMutableSet {
    /// `Foundation.NSMutableSet.init(array:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(array:)"))]
    pub fn with_array(platform: Platform, array: &[&NsObject]) -> NsMutableSet {
        let _ = array;
        platform.never()
    }
}
