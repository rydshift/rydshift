// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsObject {
    /// `ObjectiveC.NSObject.mutableArrayValue(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mutableArrayValue(forKey:)"))]
    pub fn mutable_array_value_for_key(&self, key: &str) -> NsMutableArray {
        let _ = key;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.mutableOrderedSetValue(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "mutableOrderedSetValue(forKey:)")
    )]
    pub fn mutable_ordered_set_value_for_key(&self, key: &str) -> NsMutableOrderedSet {
        let _ = key;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.mutableSetValue(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mutableSetValue(forKey:)"))]
    pub fn mutable_set_value_for_key(&self, key: &str) -> NsMutableSet {
        let _ = key;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.mutableArrayValue(forKeyPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "mutableArrayValue(forKeyPath:)")
    )]
    pub fn mutable_array_value_for_key_path(&self, key_path: &str) -> NsMutableArray {
        let _ = key_path;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.mutableOrderedSetValue(forKeyPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "mutableOrderedSetValue(forKeyPath:)")
    )]
    pub fn mutable_ordered_set_value_for_key_path(&self, key_path: &str) -> NsMutableOrderedSet {
        let _ = key_path;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.mutableSetValue(forKeyPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "mutableSetValue(forKeyPath:)")
    )]
    pub fn mutable_set_value_for_key_path(&self, key_path: &str) -> NsMutableSet {
        let _ = key_path;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.setNilValueForKey(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNilValueForKey(_:)"))]
    pub fn set_nil_value_for_key(&self, key: &str) {
        let _ = key;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.isLike(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isLike(_:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn is_like(&self, object: &str) -> bool {
        let _ = object;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.isCaseInsensitiveLike(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "isCaseInsensitiveLike(_:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn is_case_insensitive_like(&self, object: &str) -> bool {
        let _ = object;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

impl NsObject {
    /// `ObjectiveC.NSObject.load()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "load()"))]
    pub fn load(platform: Platform) {
        platform.never()
    }

    /// `ObjectiveC.NSObject.initialize()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "initialize()"))]
    pub fn initialize(platform: Platform) {
        platform.never()
    }

    /// `ObjectiveC.NSObject.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsObject {
        platform.never()
    }

    /// `ObjectiveC.NSObject.hash()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "hash()"))]
    pub fn hash(platform: Platform) -> isize {
        platform.never()
    }

    /// `ObjectiveC.NSObject.description()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "description()"))]
    pub fn description(platform: Platform) -> String {
        platform.never()
    }

    /// `ObjectiveC.NSObject.debugDescription()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "debugDescription()"))]
    pub fn debug_description(platform: Platform) -> String {
        platform.never()
    }
}

/// `Foundation.NSOrderedCollectionChange`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSOrderedCollectionChange")
)]
pub struct NsOrderedCollectionChange {
    absent: Absent,
}

impl Clone for NsOrderedCollectionChange {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsOrderedCollectionChange {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSOrderedCollectionChange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsOrderedCollectionChange> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsOrderedCollectionChange) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsOrderedCollectionChange {
    /// `Foundation.NSOrderedCollectionChange.changeType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "changeType"))]
    pub fn change_type(&self) -> NsCollectionChangeType {
        match self.absent {}
    }

    /// `Foundation.NSOrderedCollectionChange.index`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "index"))]
    pub fn index_(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSOrderedCollectionChange.associatedIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "associatedIndex"))]
    pub fn associated_index(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.NSOrderedCollectionDifference`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSOrderedCollectionDifference")
)]
pub struct NsOrderedCollectionDifference {
    absent: Absent,
}

impl Clone for NsOrderedCollectionDifference {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsOrderedCollectionDifference {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSOrderedCollectionDifference`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsOrderedCollectionDifference> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsOrderedCollectionDifference) -> bool {
        let _ = other;
        match self.absent {}
    }
}
