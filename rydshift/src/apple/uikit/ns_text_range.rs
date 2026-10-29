// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.NSTextRange`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSTextRange"))]
pub struct NsTextRange {
    pub(crate) absent: Absent,
}

impl Clone for NsTextRange {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextRange {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSTextRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextRange> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextRange) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextRange {
    /// `UIKit.NSTextRange.init(location:end:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(location:end:)"))]
    pub fn with_location_end(
        platform: Platform,
        location: &AnyNsTextLocation,
        end_location: Option<&AnyNsTextLocation>,
    ) -> Option<NsTextRange> {
        let _ = (location, end_location);
        platform.never()
    }

    /// `UIKit.NSTextRange.init(location:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(location:)"))]
    pub fn with_location(platform: Platform, location: &AnyNsTextLocation) -> NsTextRange {
        let _ = location;
        platform.never()
    }

    /// `UIKit.NSTextRange.isEmpty`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEmpty"))]
    pub fn is_empty(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.NSTextRange.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location"))]
    pub fn location(&self) -> AnyNsTextLocation {
        match self.absent {}
    }

    /// `UIKit.NSTextRange.endLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endLocation"))]
    pub fn end_location(&self) -> AnyNsTextLocation {
        match self.absent {}
    }

    /// `UIKit.NSTextRange.isEqual(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(to:)"))]
    pub fn is_equal(&self, text_range: &NsTextRange) -> bool {
        let _ = text_range;
        match self.absent {}
    }

    /// `UIKit.NSTextRange.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains_any_ns_text_location(&self, location: &AnyNsTextLocation) -> bool {
        let _ = location;
        match self.absent {}
    }

    /// `UIKit.NSTextRange.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains_ns_text_range(&self, text_range: &NsTextRange) -> bool {
        let _ = text_range;
        match self.absent {}
    }

    /// `UIKit.NSTextRange.intersects(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersects(_:)"))]
    pub fn intersects(&self, text_range: &NsTextRange) -> bool {
        let _ = text_range;
        match self.absent {}
    }

    /// `UIKit.NSTextRange.intersection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersection(_:)"))]
    pub fn intersection(&self, text_range: &NsTextRange) -> Option<NsTextRange> {
        let _ = text_range;
        match self.absent {}
    }
}

impl NsTextRange {
    /// `UIKit.NSTextRange.union(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "union(_:)"))]
    pub fn union_(&self, text_range: &NsTextRange) -> NsTextRange {
        let _ = text_range;
        match self.absent {}
    }

    /// `UIKit.NSTextRange.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextRange {
        platform.never()
    }
}

/// `UIKit.NSTextScalingType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.NSTextScalingType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextScalingType(pub isize);

impl NsTextScalingType {
    /// `UIKit.NSTextScalingType.standard`.
    pub const STANDARD: NsTextScalingType = NsTextScalingType(0);

    /// `UIKit.NSTextScalingType.iOS`.
    pub const I_OS: NsTextScalingType = NsTextScalingType(1);
}

/// `UIKit.NSTextSelection`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSTextSelection"))]
pub struct NsTextSelection {
    pub(crate) absent: Absent,
}

impl Clone for NsTextSelection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextSelection {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSTextSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextSelection> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextSelection) -> bool {
        let _ = other;
        match self.absent {}
    }
}
