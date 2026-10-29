// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsKeyValueOperator {
    /// `Foundation.NSKeyValueOperator.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsKeyValueOperator {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSKeyValueOperator.averageKeyValueOperator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "averageKeyValueOperator")
    )]
    pub fn average_key_value_operator(platform: Platform) -> NsKeyValueOperator {
        platform.never()
    }

    /// `Foundation.NSKeyValueOperator.countKeyValueOperator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "countKeyValueOperator")
    )]
    pub fn count_key_value_operator(platform: Platform) -> NsKeyValueOperator {
        platform.never()
    }

    /// `Foundation.NSKeyValueOperator.distinctUnionOfArraysKeyValueOperator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "distinctUnionOfArraysKeyValueOperator")
    )]
    pub fn distinct_union_of_arrays_key_value_operator(platform: Platform) -> NsKeyValueOperator {
        platform.never()
    }

    /// `Foundation.NSKeyValueOperator.distinctUnionOfObjectsKeyValueOperator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "distinctUnionOfObjectsKeyValueOperator")
    )]
    pub fn distinct_union_of_objects_key_value_operator(platform: Platform) -> NsKeyValueOperator {
        platform.never()
    }

    /// `Foundation.NSKeyValueOperator.distinctUnionOfSetsKeyValueOperator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "distinctUnionOfSetsKeyValueOperator")
    )]
    pub fn distinct_union_of_sets_key_value_operator(platform: Platform) -> NsKeyValueOperator {
        platform.never()
    }

    /// `Foundation.NSKeyValueOperator.maximumKeyValueOperator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "maximumKeyValueOperator")
    )]
    pub fn maximum_key_value_operator(platform: Platform) -> NsKeyValueOperator {
        platform.never()
    }

    /// `Foundation.NSKeyValueOperator.minimumKeyValueOperator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "minimumKeyValueOperator")
    )]
    pub fn minimum_key_value_operator(platform: Platform) -> NsKeyValueOperator {
        platform.never()
    }

    /// `Foundation.NSKeyValueOperator.sumKeyValueOperator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sumKeyValueOperator")
    )]
    pub fn sum_key_value_operator(platform: Platform) -> NsKeyValueOperator {
        platform.never()
    }

    /// `Foundation.NSKeyValueOperator.unionOfArraysKeyValueOperator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "unionOfArraysKeyValueOperator")
    )]
    pub fn union_of_arrays_key_value_operator(platform: Platform) -> NsKeyValueOperator {
        platform.never()
    }
}

impl NsKeyValueOperator {
    /// `Foundation.NSKeyValueOperator.unionOfObjectsKeyValueOperator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "unionOfObjectsKeyValueOperator")
    )]
    pub fn union_of_objects_key_value_operator(platform: Platform) -> NsKeyValueOperator {
        platform.never()
    }

    /// `Foundation.NSKeyValueOperator.unionOfSetsKeyValueOperator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "unionOfSetsKeyValueOperator")
    )]
    pub fn union_of_sets_key_value_operator(platform: Platform) -> NsKeyValueOperator {
        platform.never()
    }
}

/// `Foundation.NSKeyValueSetMutationKind`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSKeyValueSetMutationKind")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsKeyValueSetMutationKind(pub usize);

impl NsKeyValueSetMutationKind {
    /// `Foundation.NSKeyValueSetMutationKind.union`.
    pub const UNION: NsKeyValueSetMutationKind = NsKeyValueSetMutationKind(1);

    /// `Foundation.NSKeyValueSetMutationKind.minus`.
    pub const MINUS: NsKeyValueSetMutationKind = NsKeyValueSetMutationKind(2);

    /// `Foundation.NSKeyValueSetMutationKind.intersect`.
    pub const INTERSECT: NsKeyValueSetMutationKind = NsKeyValueSetMutationKind(3);

    /// `Foundation.NSKeyValueSetMutationKind.set`.
    pub const SET: NsKeyValueSetMutationKind = NsKeyValueSetMutationKind(4);
}

/// `Foundation.NSKeyValueSharedObservers`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSKeyValueSharedObservers")
)]
pub struct NsKeyValueSharedObservers {
    pub(crate) absent: Absent,
}

impl Clone for NsKeyValueSharedObservers {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsKeyValueSharedObservers {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSKeyValueSharedObservers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsKeyValueSharedObservers> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsKeyValueSharedObservers) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsKeyValueSharedObservers {
    /// `Foundation.NSKeyValueSharedObservers.snapshot()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "snapshot()"))]
    pub fn snapshot(&self) -> NsKeyValueSharedObserversSnapshot {
        match self.absent {}
    }

    /// `Foundation.NSKeyValueSharedObservers.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsKeyValueSharedObservers {
        platform.never()
    }
}

/// `Foundation.NSKeyValueSharedObserversSnapshot`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSKeyValueSharedObserversSnapshot")
)]
pub struct NsKeyValueSharedObserversSnapshot {
    pub(crate) absent: Absent,
}

impl Clone for NsKeyValueSharedObserversSnapshot {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsKeyValueSharedObserversSnapshot {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSKeyValueSharedObserversSnapshot`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsKeyValueSharedObserversSnapshot> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsKeyValueSharedObserversSnapshot) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsKeyValueSharedObserversSnapshot {
    /// `Foundation.NSKeyValueSharedObserversSnapshot.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsKeyValueSharedObserversSnapshot {
        platform.never()
    }
}
