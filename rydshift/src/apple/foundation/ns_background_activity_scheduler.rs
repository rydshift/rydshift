// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSBackgroundActivityScheduler`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSBackgroundActivityScheduler",
        available = "macOS 15.0"
    )
)]
pub struct NsBackgroundActivityScheduler {
    pub(crate) absent: Absent,
}

impl Clone for NsBackgroundActivityScheduler {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsBackgroundActivityScheduler {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSBackgroundActivityScheduler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsBackgroundActivityScheduler> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsBackgroundActivityScheduler) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsBackgroundActivityScheduler {
    /// `Foundation.NSBackgroundActivityScheduler.init(identifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(identifier:)", available = "macOS 15.0")
    )]
    pub fn with_identifier(platform: Platform, identifier: &str) -> NsBackgroundActivityScheduler {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.NSBackgroundActivityScheduler.identifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "identifier", available = "macOS 15.0")
    )]
    pub fn identifier(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSBackgroundActivityScheduler.qualityOfService`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "qualityOfService", available = "macOS 15.0")
    )]
    pub fn quality_of_service(&self) -> QualityOfService {
        match self.absent {}
    }

    /// Sets `Foundation.NSBackgroundActivityScheduler.qualityOfService`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "qualityOfService", set, available = "macOS 15.0")
    )]
    pub fn set_quality_of_service(&self, value: QualityOfService) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSBackgroundActivityScheduler.repeats`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "repeats", available = "macOS 15.0")
    )]
    pub fn repeats(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSBackgroundActivityScheduler.repeats`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "repeats", set, available = "macOS 15.0")
    )]
    pub fn set_repeats(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSBackgroundActivityScheduler.interval`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "interval", available = "macOS 15.0")
    )]
    pub fn interval(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `Foundation.NSBackgroundActivityScheduler.interval`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "interval", set, available = "macOS 15.0")
    )]
    pub fn set_interval(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSBackgroundActivityScheduler.tolerance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "tolerance", available = "macOS 15.0")
    )]
    pub fn tolerance(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `Foundation.NSBackgroundActivityScheduler.tolerance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "tolerance", set, available = "macOS 15.0")
    )]
    pub fn set_tolerance(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl NsBackgroundActivityScheduler {
    /// `Foundation.NSBackgroundActivityScheduler.invalidate()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidate()", available = "macOS 15.0")
    )]
    pub fn invalidate(&self) {
        match self.absent {}
    }

    /// `Foundation.NSBackgroundActivityScheduler.shouldDefer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shouldDefer", available = "macOS 15.0")
    )]
    pub fn should_defer(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSBackgroundActivityScheduler.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> NsBackgroundActivityScheduler {
        platform.never()
    }
}

/// `Foundation.NSBinarySearchingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSBinarySearchingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsBinarySearchingOptions(pub usize);

impl NsBinarySearchingOptions {
    /// `Foundation.NSBinarySearchingOptions.firstEqual`.
    pub const FIRST_EQUAL: NsBinarySearchingOptions = NsBinarySearchingOptions(256);

    /// `Foundation.NSBinarySearchingOptions.lastEqual`.
    pub const LAST_EQUAL: NsBinarySearchingOptions = NsBinarySearchingOptions(512);

    /// `Foundation.NSBinarySearchingOptions.insertionIndex`.
    pub const INSERTION_INDEX: NsBinarySearchingOptions = NsBinarySearchingOptions(1024);
}

impl std::ops::BitOr for NsBinarySearchingOptions {
    type Output = NsBinarySearchingOptions;

    fn bitor(self, other: NsBinarySearchingOptions) -> NsBinarySearchingOptions {
        NsBinarySearchingOptions(self.0 | other.0)
    }
}
