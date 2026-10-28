// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSDictionary.Iterator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSDictionary.Iterator")
)]
pub struct NsDictionaryIterator {
    pub(crate) absent: Absent,
}

impl Clone for NsDictionaryIterator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDictionaryIterator {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDictionaryIterator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `Foundation.NSDistributedLock`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSDistributedLock",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsDistributedLock {
    pub(crate) absent: Absent,
}

impl Clone for NsDistributedLock {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDistributedLock {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSDistributedLock`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDistributedLock> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDistributedLock) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDistributedLock {
    /// `Foundation.NSDistributedLock.init(path:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(path:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_path(platform: Platform, path: &str) -> Option<NsDistributedLock> {
        let _ = path;
        platform.never()
    }

    /// `Foundation.NSDistributedLock.try()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "try()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn try_(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSDistributedLock.unlock()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "unlock()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn unlock(&self) {
        match self.absent {}
    }

    /// `Foundation.NSDistributedLock.break()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "break()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn break_(&self) {
        match self.absent {}
    }

    /// `Foundation.NSDistributedLock.lockDate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "lockDate", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn lock_date(&self) -> Date {
        match self.absent {}
    }
}

/// `Foundation.NSEdgeInsets`.
#[cfg_attr(rydshift, rydshift_tool::apple(record = "Foundation.NSEdgeInsets"))]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct NsEdgeInsets {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "top"))]
    pub top: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "left"))]
    pub left: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "bottom"))]
    pub bottom: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "right"))]
    pub right: f64,
}

impl NsEdgeInsets {
    /// `Foundation.NSEdgeInsets.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsEdgeInsets {
        platform.never()
    }

    /// `Foundation.NSEdgeInsets.init(top:left:bottom:right:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(top:left:bottom:right:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_top_left_bottom_right(
        platform: Platform,
        top: f64,
        left: f64,
        bottom: f64,
        right: f64,
    ) -> NsEdgeInsets {
        let _ = (top, left, bottom, right);
        platform.never()
    }
}

/// `Foundation.NSEnumerationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSEnumerationOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsEnumerationOptions(pub usize);

impl NsEnumerationOptions {
    /// `Foundation.NSEnumerationOptions.concurrent`.
    pub const CONCURRENT: NsEnumerationOptions = NsEnumerationOptions(1);

    /// `Foundation.NSEnumerationOptions.reverse`.
    pub const REVERSE: NsEnumerationOptions = NsEnumerationOptions(2);
}

impl std::ops::BitOr for NsEnumerationOptions {
    type Output = NsEnumerationOptions;

    fn bitor(self, other: NsEnumerationOptions) -> NsEnumerationOptions {
        NsEnumerationOptions(self.0 | other.0)
    }
}

/// `Foundation.NSEnumerator`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSEnumerator"))]
pub struct NsEnumerator {
    pub(crate) absent: Absent,
}

impl Clone for NsEnumerator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsEnumerator {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSEnumerator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsEnumerator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsEnumerator) -> bool {
        let _ = other;
        match self.absent {}
    }
}
