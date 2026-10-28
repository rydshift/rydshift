// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl std::ops::BitOr for NsEnumerationOptions {
    type Output = NsEnumerationOptions;

    fn bitor(self, other: NsEnumerationOptions) -> NsEnumerationOptions {
        NsEnumerationOptions(self.0 | other.0)
    }
}

impl NsEnumerationOptions {
    /// `Foundation.NSEnumerationOptions.concurrent`.
    pub const CONCURRENT: NsEnumerationOptions = NsEnumerationOptions(1);

    /// `Foundation.NSEnumerationOptions.reverse`.
    pub const REVERSE: NsEnumerationOptions = NsEnumerationOptions(2);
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

impl NsEnumerator {
    /// `Foundation.NSEnumerator.makeIterator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeIterator()"))]
    pub fn make_iterator(&self) -> NsFastEnumerationIterator {
        match self.absent {}
    }

    /// `Foundation.NSEnumerator.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsEnumerator {
        platform.never()
    }
}

/// `Foundation.NSError`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSError"))]
pub struct NsError {
    pub(crate) absent: Absent,
}

impl Clone for NsError {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsError {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSError`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsError> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsError) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsError {
    /// `Foundation.NSError.domain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "domain"))]
    pub fn domain(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSError.code`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "code"))]
    pub fn code(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSError.localizedDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedDescription"))]
    pub fn localized_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSError.localizedFailureReason`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedFailureReason"))]
    pub fn localized_failure_reason(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSError.localizedRecoverySuggestion`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "localizedRecoverySuggestion")
    )]
    pub fn localized_recovery_suggestion(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSError.localizedRecoveryOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedRecoveryOptions"))]
    pub fn localized_recovery_options(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// `Foundation.NSError.helpAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "helpAnchor"))]
    pub fn help_anchor(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSError.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsError> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSError.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsError {
        platform.never()
    }

    /// `Foundation.NSError.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}
