// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any Foundation.NSItemProviderWriting`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.NSItemProviderWriting")
)]
pub struct AnyNsItemProviderWriting {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsItemProviderWriting {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsItemProviderWriting {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsItemProviderWriting) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `Foundation.NSKeyValueChange`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "Foundation.NSKeyValueChange"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsKeyValueChange(pub usize);

impl NsKeyValueChange {
    /// `Foundation.NSKeyValueChange.setting`.
    pub const SETTING: NsKeyValueChange = NsKeyValueChange(1);

    /// `Foundation.NSKeyValueChange.insertion`.
    pub const INSERTION: NsKeyValueChange = NsKeyValueChange(2);

    /// `Foundation.NSKeyValueChange.removal`.
    pub const REMOVAL: NsKeyValueChange = NsKeyValueChange(3);

    /// `Foundation.NSKeyValueChange.replacement`.
    pub const REPLACEMENT: NsKeyValueChange = NsKeyValueChange(4);
}

/// `Foundation.NSKeyValueChangeKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSKeyValueChangeKey")
)]
pub struct NsKeyValueChangeKey {
    pub(crate) absent: Absent,
}

impl Clone for NsKeyValueChangeKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsKeyValueChangeKey {
    /// `Foundation.NSKeyValueChangeKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsKeyValueChangeKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSKeyValueChangeKey.kindKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kindKey"))]
    pub fn kind_key(platform: Platform) -> NsKeyValueChangeKey {
        platform.never()
    }

    /// `Foundation.NSKeyValueChangeKey.newKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "newKey"))]
    pub fn new_key(platform: Platform) -> NsKeyValueChangeKey {
        platform.never()
    }

    /// `Foundation.NSKeyValueChangeKey.oldKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "oldKey"))]
    pub fn old_key(platform: Platform) -> NsKeyValueChangeKey {
        platform.never()
    }

    /// `Foundation.NSKeyValueChangeKey.indexesKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "indexesKey"))]
    pub fn indexes_key(platform: Platform) -> NsKeyValueChangeKey {
        platform.never()
    }

    /// `Foundation.NSKeyValueChangeKey.notificationIsPriorKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "notificationIsPriorKey")
    )]
    pub fn notification_is_prior_key(platform: Platform) -> NsKeyValueChangeKey {
        platform.never()
    }
}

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

    /// `Foundation.NSKeyValueObservation.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsKeyValueObservation {
        platform.never()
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
