// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSSortDescriptor`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSSortDescriptor"))]
pub struct NsSortDescriptor {
    pub(crate) absent: Absent,
}

impl Clone for NsSortDescriptor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSortDescriptor {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSSortDescriptor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSortDescriptor> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSortDescriptor) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSortDescriptor {
    /// `Foundation.NSSortDescriptor.init(key:ascending:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(key:ascending:)"))]
    pub fn with_key_ascending(
        platform: Platform,
        key: Option<&str>,
        ascending: bool,
    ) -> NsSortDescriptor {
        let _ = (key, ascending);
        platform.never()
    }

    /// `Foundation.NSSortDescriptor.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsSortDescriptor> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSSortDescriptor.key`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "key"))]
    pub fn key(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSSortDescriptor.ascending`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ascending"))]
    pub fn ascending(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSSortDescriptor.allowEvaluation()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "allowEvaluation()"))]
    pub fn allow_evaluation(&self) {
        match self.absent {}
    }

    /// `Foundation.NSSortDescriptor.compare(_:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:to:)"))]
    pub fn compare(&self, object_1: &NsObject, object_2: &NsObject) -> ComparisonResult {
        let _ = (object_1, object_2);
        match self.absent {}
    }

    /// `Foundation.NSSortDescriptor.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsSortDescriptor {
        platform.never()
    }

    /// `Foundation.NSSortDescriptor.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSSortDescriptor.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSString.CompareOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSString.CompareOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsStringCompareOptions(pub usize);

impl std::ops::BitOr for NsStringCompareOptions {
    type Output = NsStringCompareOptions;

    fn bitor(self, other: NsStringCompareOptions) -> NsStringCompareOptions {
        NsStringCompareOptions(self.0 | other.0)
    }
}

impl NsStringCompareOptions {
    /// `Foundation.NSString.CompareOptions.caseInsensitive`.
    pub const CASE_INSENSITIVE: NsStringCompareOptions = NsStringCompareOptions(1);

    /// `Foundation.NSString.CompareOptions.literal`.
    pub const LITERAL: NsStringCompareOptions = NsStringCompareOptions(2);

    /// `Foundation.NSString.CompareOptions.backwards`.
    pub const BACKWARDS: NsStringCompareOptions = NsStringCompareOptions(4);

    /// `Foundation.NSString.CompareOptions.anchored`.
    pub const ANCHORED: NsStringCompareOptions = NsStringCompareOptions(8);

    /// `Foundation.NSString.CompareOptions.numeric`.
    pub const NUMERIC: NsStringCompareOptions = NsStringCompareOptions(64);

    /// `Foundation.NSString.CompareOptions.diacriticInsensitive`.
    pub const DIACRITIC_INSENSITIVE: NsStringCompareOptions = NsStringCompareOptions(128);

    /// `Foundation.NSString.CompareOptions.widthInsensitive`.
    pub const WIDTH_INSENSITIVE: NsStringCompareOptions = NsStringCompareOptions(256);

    /// `Foundation.NSString.CompareOptions.forcedOrdering`.
    pub const FORCED_ORDERING: NsStringCompareOptions = NsStringCompareOptions(512);

    /// `Foundation.NSString.CompareOptions.regularExpression`.
    pub const REGULAR_EXPRESSION: NsStringCompareOptions = NsStringCompareOptions(1024);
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
