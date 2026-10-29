// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsObject {
    /// `ObjectiveC.NSObject.setNilValueForKey(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNilValueForKey(_:)"))]
    pub fn set_nil_value_for_key(&self, key: &str) {
        let _ = key;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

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

    /// `ObjectiveC.NSObject.isEqual(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(_:)"))]
    pub fn is_equal(&self, object: Option<&NsObject>) -> bool {
        let _ = object;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.hash`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hash"))]
    pub fn hash_(&self) -> isize {
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.self()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "self()"))]
    pub fn self_(&self) -> NsObject {
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.isProxy()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isProxy()"))]
    pub fn is_proxy(&self) -> bool {
        match self.absent {}
    }
}

/// `Foundation.NSOrderedCollectionChange`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSOrderedCollectionChange")
)]
pub struct NsOrderedCollectionChange {
    pub(crate) absent: Absent,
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

    /// `Foundation.NSOrderedCollectionChange.init(object:type:index:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(object:type:index:)"))]
    pub fn with_object_type_index(
        platform: Platform,
        an_object: Option<&NsObject>,
        type_: NsCollectionChangeType,
        index: isize,
    ) -> NsOrderedCollectionChange {
        let _ = (an_object, type_, index);
        platform.never()
    }

    /// `Foundation.NSOrderedCollectionChange.init(object:type:index:associatedIndex:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(object:type:index:associatedIndex:)")
    )]
    pub fn with_object_type_index_associated_index(
        platform: Platform,
        an_object: Option<&NsObject>,
        type_: NsCollectionChangeType,
        index: isize,
        associated_index: isize,
    ) -> NsOrderedCollectionChange {
        let _ = (an_object, type_, index, associated_index);
        platform.never()
    }

    /// `Foundation.NSOrderedCollectionChange.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsOrderedCollectionChange {
        platform.never()
    }
}

/// `Foundation.NSOrderedCollectionDifference`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSOrderedCollectionDifference")
)]
pub struct NsOrderedCollectionDifference {
    pub(crate) absent: Absent,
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
