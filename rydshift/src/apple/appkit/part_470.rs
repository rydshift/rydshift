// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextParagraph {
    /// `AppKit.NSTextParagraph.init(attributedString:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(attributedString:)"))]
    pub fn with_attributed_string(
        platform: Platform,
        attributed_string: Option<&NsAttributedString>,
    ) -> NsTextParagraph {
        let _ = attributed_string;
        platform.never()
    }

    /// `AppKit.NSTextParagraph.attributedString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedString"))]
    pub fn attributed_string(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// `AppKit.NSTextParagraph.paragraphContentRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paragraphContentRange"))]
    pub fn paragraph_content_range(&self) -> Option<NsTextRange> {
        match self.absent {}
    }

    /// `AppKit.NSTextParagraph.paragraphSeparatorRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paragraphSeparatorRange"))]
    pub fn paragraph_separator_range(&self) -> Option<NsTextRange> {
        match self.absent {}
    }

    /// `AppKit.NSTextParagraph.init(textContentManager:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textContentManager:)"))]
    pub fn with_text_content_manager(
        platform: Platform,
        text_content_manager: Option<&NsTextContentManager>,
    ) -> NsTextParagraph {
        let _ = text_content_manager;
        platform.never()
    }

    /// `AppKit.NSTextParagraph.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextParagraph {
        platform.never()
    }
}

/// `AppKit.NSTextRange`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextRange"))]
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

    /// The value, where `object` is a `AppKit.NSTextRange`.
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
    /// `AppKit.NSTextRange.init(location:end:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(location:end:)"))]
    pub fn with_location_end(
        platform: Platform,
        location: &AnyNsTextLocation,
        end_location: Option<&AnyNsTextLocation>,
    ) -> Option<NsTextRange> {
        let _ = (location, end_location);
        platform.never()
    }

    /// `AppKit.NSTextRange.init(location:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(location:)"))]
    pub fn with_location(platform: Platform, location: &AnyNsTextLocation) -> NsTextRange {
        let _ = location;
        platform.never()
    }

    /// `AppKit.NSTextRange.isEmpty`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEmpty"))]
    pub fn is_empty(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTextRange.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location"))]
    pub fn location(&self) -> AnyNsTextLocation {
        match self.absent {}
    }

    /// `AppKit.NSTextRange.endLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endLocation"))]
    pub fn end_location(&self) -> AnyNsTextLocation {
        match self.absent {}
    }

    /// `AppKit.NSTextRange.isEqual(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(to:)"))]
    pub fn is_equal(&self, text_range: &NsTextRange) -> bool {
        let _ = text_range;
        match self.absent {}
    }

    /// `AppKit.NSTextRange.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains_any_ns_text_location(&self, location: &AnyNsTextLocation) -> bool {
        let _ = location;
        match self.absent {}
    }

    /// `AppKit.NSTextRange.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains_ns_text_range(&self, text_range: &NsTextRange) -> bool {
        let _ = text_range;
        match self.absent {}
    }

    /// `AppKit.NSTextRange.intersects(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersects(_:)"))]
    pub fn intersects(&self, text_range: &NsTextRange) -> bool {
        let _ = text_range;
        match self.absent {}
    }

    /// `AppKit.NSTextRange.intersection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersection(_:)"))]
    pub fn intersection(&self, text_range: &NsTextRange) -> Option<NsTextRange> {
        let _ = text_range;
        match self.absent {}
    }
}

impl NsTextRange {
    /// `AppKit.NSTextRange.union(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "union(_:)"))]
    pub fn union_(&self, text_range: &NsTextRange) -> NsTextRange {
        let _ = text_range;
        match self.absent {}
    }
}

/// `AppKit.NSTextScalingType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSTextScalingType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextScalingType(pub isize);

impl NsTextScalingType {
    /// `AppKit.NSTextScalingType.standard`.
    pub const STANDARD: NsTextScalingType = NsTextScalingType(0);

    /// `AppKit.NSTextScalingType.iOS`.
    pub const I_OS: NsTextScalingType = NsTextScalingType(1);
}

/// `AppKit.NSTextSelection`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextSelection"))]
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

    /// The value, where `object` is a `AppKit.NSTextSelection`.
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
