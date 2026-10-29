// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSKeyValueObservation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSKeyValueObservation")
)]
pub struct NsKeyValueObservation {
    pub(crate) absent: Absent,
}

impl Clone for NsKeyValueObservation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsKeyValueObservation {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSKeyValueObservation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsKeyValueObservation> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsKeyValueObservation) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsKeyValueObservation {
    /// `Foundation.NSKeyValueObservation.invalidate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidate()"))]
    pub fn invalidate(&self) {
        match self.absent {}
    }
}

/// `Foundation.NSKeyValueObservedChange`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSKeyValueObservedChange")
)]
pub struct NsKeyValueObservedChange<Value> {
    pub(crate) absent: Absent,
    value: PhantomData<Value>,
}

impl<Value> Clone for NsKeyValueObservedChange<Value> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.value;
        match self.absent {}
    }
}

impl<Value> NsKeyValueObservedChange<Value> {
    /// `Foundation.NSKeyValueObservedChange.kind`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "kind"))]
    pub fn kind(&self) -> NsKeyValueChange {
        match self.absent {}
    }

    /// `Foundation.NSKeyValueObservedChange.newValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "newValue"))]
    pub fn new_value(&self) -> Option<Value>
    where
        Value: Copy,
    {
        match self.absent {}
    }

    /// `Foundation.NSKeyValueObservedChange.oldValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "oldValue"))]
    pub fn old_value(&self) -> Option<Value>
    where
        Value: Copy,
    {
        match self.absent {}
    }

    /// `Foundation.NSKeyValueObservedChange.indexes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexes"))]
    pub fn indexes(&self) -> Option<IndexSet> {
        match self.absent {}
    }

    /// `Foundation.NSKeyValueObservedChange.isPrior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPrior"))]
    pub fn is_prior(&self) -> bool {
        match self.absent {}
    }
}

/// `Foundation.NSKeyValueObservingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSKeyValueObservingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsKeyValueObservingOptions(pub usize);

impl std::ops::BitOr for NsKeyValueObservingOptions {
    type Output = NsKeyValueObservingOptions;

    fn bitor(self, other: NsKeyValueObservingOptions) -> NsKeyValueObservingOptions {
        NsKeyValueObservingOptions(self.0 | other.0)
    }
}

impl NsKeyValueObservingOptions {
    /// `Foundation.NSKeyValueObservingOptions.new`.
    pub const NEW: NsKeyValueObservingOptions = NsKeyValueObservingOptions(1);

    /// `Foundation.NSKeyValueObservingOptions.old`.
    pub const OLD: NsKeyValueObservingOptions = NsKeyValueObservingOptions(2);

    /// `Foundation.NSKeyValueObservingOptions.initial`.
    pub const INITIAL: NsKeyValueObservingOptions = NsKeyValueObservingOptions(4);

    /// `Foundation.NSKeyValueObservingOptions.prior`.
    pub const PRIOR: NsKeyValueObservingOptions = NsKeyValueObservingOptions(8);
}

/// `Foundation.NSKeyValueOperator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSKeyValueOperator")
)]
pub struct NsKeyValueOperator {
    pub(crate) absent: Absent,
}

impl Clone for NsKeyValueOperator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
