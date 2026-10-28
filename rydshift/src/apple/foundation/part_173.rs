// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMutableDictionary {
    /// `Foundation.NSMutableDictionary.removeObject(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObject(forKey:)"))]
    pub fn remove_object(&self, a_key: &NsObject) {
        let _ = a_key;
        match self.absent {}
    }

    /// `Foundation.NSMutableDictionary.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMutableDictionary {
        platform.never()
    }

    /// `Foundation.NSMutableDictionary.init(capacity:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(capacity:)"))]
    pub fn with_capacity(platform: Platform, num_items: isize) -> NsMutableDictionary {
        let _ = num_items;
        platform.never()
    }

    /// `Foundation.NSMutableDictionary.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsMutableDictionary> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSMutableDictionary.removeAllObjects()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllObjects()"))]
    pub fn remove_all_objects(&self) {
        match self.absent {}
    }

    /// `Foundation.NSMutableDictionary.removeObjects(forKeys:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObjects(forKeys:)"))]
    pub fn remove_objects(&self, key_array: &[&NsObject]) {
        let _ = key_array;
        match self.absent {}
    }

    /// `Foundation.NSMutableDictionary.init(sharedKeySet:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(sharedKeySet:)"))]
    pub fn with_shared_key_set(platform: Platform, keyset: &NsObject) -> NsMutableDictionary {
        let _ = keyset;
        platform.never()
    }

    /// `Foundation.NSMutableDictionary.setValue(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setValue(_:forKey:)"))]
    pub fn set_value(&self, value: Option<&NsObject>, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }

    /// `Foundation.NSMutableDictionary.init(dictionary:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(dictionary:)"))]
    pub fn with_dictionary(
        platform: Platform,
        other_dictionary: &NsDictionary,
    ) -> NsMutableDictionary {
        let _ = other_dictionary;
        platform.never()
    }
}

/// `Foundation.NSMutableIndexSet`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSMutableIndexSet"))]
pub struct NsMutableIndexSet {
    pub(crate) absent: Absent,
}

impl Clone for NsMutableIndexSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMutableIndexSet {
    /// The value as a `Foundation.NSIndexSet`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_index_set(&self) -> NsIndexSet {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSMutableIndexSet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMutableIndexSet> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMutableIndexSet) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMutableIndexSet {
    /// `Foundation.NSMutableIndexSet.add(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "add(_:)"))]
    pub fn add_index_set(&self, index_set: &IndexSet) {
        let _ = index_set;
        match self.absent {}
    }

    /// `Foundation.NSMutableIndexSet.remove(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(_:)"))]
    pub fn remove_index_set(&self, index_set: &IndexSet) {
        let _ = index_set;
        match self.absent {}
    }

    /// `Foundation.NSMutableIndexSet.removeAllIndexes()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllIndexes()"))]
    pub fn remove_all_indexes(&self) {
        match self.absent {}
    }

    /// `Foundation.NSMutableIndexSet.add(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "add(_:)"))]
    pub fn add_isize(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMutableIndexSet.remove(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(_:)"))]
    pub fn remove_isize(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMutableIndexSet.add(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "add(in:)"))]
    pub fn add_in(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSMutableIndexSet.remove(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(in:)"))]
    pub fn remove_in(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSMutableIndexSet.shiftIndexesStarting(at:by:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "shiftIndexesStarting(at:by:)")
    )]
    pub fn shift_indexes_starting(&self, index: isize, delta: isize) {
        let _ = (index, delta);
        match self.absent {}
    }

    /// `Foundation.NSMutableIndexSet.init(indexesIn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(indexesIn:)"))]
    pub fn with_indexes_in(platform: Platform, range: NsRange) -> NsMutableIndexSet {
        let _ = range;
        platform.never()
    }

    /// `Foundation.NSMutableIndexSet.init(indexSet:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(indexSet:)"))]
    pub fn with_index_set(platform: Platform, index_set: &IndexSet) -> NsMutableIndexSet {
        let _ = index_set;
        platform.never()
    }
}

impl NsMutableIndexSet {
    /// `Foundation.NSMutableIndexSet.init(index:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(index:)"))]
    pub fn with_index(platform: Platform, value: isize) -> NsMutableIndexSet {
        let _ = value;
        platform.never()
    }

    /// `Foundation.NSMutableIndexSet.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsMutableIndexSet> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSMutableIndexSet.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMutableIndexSet {
        platform.never()
    }
}
