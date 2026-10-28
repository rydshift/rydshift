// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSSwappedDouble`.
#[cfg_attr(rydshift, rydshift_tool::apple(record = "Foundation.NSSwappedDouble"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSwappedDouble {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "v"))]
    pub v: u64,
}

impl NsSwappedDouble {
    /// `Foundation.NSSwappedDouble.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsSwappedDouble {
        platform.never()
    }

    /// `Foundation.NSSwappedDouble.init(v:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(v:)"))]
    pub fn with_v(platform: Platform, v: u64) -> NsSwappedDouble {
        let _ = v;
        platform.never()
    }
}

/// `Foundation.NSSwappedFloat`.
#[cfg_attr(rydshift, rydshift_tool::apple(record = "Foundation.NSSwappedFloat"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSwappedFloat {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "v"))]
    pub v: u32,
}

impl NsSwappedFloat {
    /// `Foundation.NSSwappedFloat.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsSwappedFloat {
        platform.never()
    }

    /// `Foundation.NSSwappedFloat.init(v:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(v:)"))]
    pub fn with_v(platform: Platform, v: u32) -> NsSwappedFloat {
        let _ = v;
        platform.never()
    }
}

/// `Foundation.NSTextCheckingKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSTextCheckingKey")
)]
pub struct NsTextCheckingKey {
    pub(crate) absent: Absent,
}

impl Clone for NsTextCheckingKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextCheckingKey {
    /// `Foundation.NSTextCheckingKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsTextCheckingKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsTextCheckingKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.jobTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "jobTitle"))]
    pub fn job_title(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.organization`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "organization"))]
    pub fn organization(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.street`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "street"))]
    pub fn street(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.city`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "city"))]
    pub fn city(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "state"))]
    pub fn state(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.zip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zip"))]
    pub fn zip(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.country`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "country"))]
    pub fn country(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }
}

impl NsTextCheckingKey {
    /// `Foundation.NSTextCheckingKey.phone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "phone"))]
    pub fn phone(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.airline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "airline"))]
    pub fn airline(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.flight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "flight"))]
    pub fn flight(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }
}

/// `Foundation.NSTextCheckingResult`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSTextCheckingResult")
)]
pub struct NsTextCheckingResult {
    pub(crate) absent: Absent,
}

impl Clone for NsTextCheckingResult {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextCheckingResult {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSTextCheckingResult`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextCheckingResult> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextCheckingResult) -> bool {
        let _ = other;
        match self.absent {}
    }
}
