// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSAttributedString.TextHighlightColorScheme`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSAttributedString.TextHighlightColorScheme")
)]
pub struct NsAttributedStringTextHighlightColorScheme {
    pub(crate) absent: Absent,
}

impl Clone for NsAttributedStringTextHighlightColorScheme {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAttributedStringTextHighlightColorScheme {
    /// `AppKit.NSAttributedString.TextHighlightColorScheme.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", module = "AppKit"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsAttributedStringTextHighlightColorScheme {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextHighlightColorScheme.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", module = "AppKit")
    )]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAttributedStringTextHighlightColorScheme {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextHighlightColorScheme.default`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "default", module = "AppKit")
    )]
    pub fn default(platform: Platform) -> NsAttributedStringTextHighlightColorScheme {
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextHighlightColorScheme.purple`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "purple", module = "AppKit")
    )]
    pub fn purple(platform: Platform) -> NsAttributedStringTextHighlightColorScheme {
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextHighlightColorScheme.pink`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "pink", module = "AppKit")
    )]
    pub fn pink(platform: Platform) -> NsAttributedStringTextHighlightColorScheme {
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextHighlightColorScheme.orange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "orange", module = "AppKit")
    )]
    pub fn orange(platform: Platform) -> NsAttributedStringTextHighlightColorScheme {
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextHighlightColorScheme.mint`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "mint", module = "AppKit")
    )]
    pub fn mint(platform: Platform) -> NsAttributedStringTextHighlightColorScheme {
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextHighlightColorScheme.blue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "blue", module = "AppKit")
    )]
    pub fn blue(platform: Platform) -> NsAttributedStringTextHighlightColorScheme {
        platform.never()
    }
}

/// `Foundation.NSAttributedString.TextHighlightStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSAttributedString.TextHighlightStyle")
)]
pub struct NsAttributedStringTextHighlightStyle {
    pub(crate) absent: Absent,
}

impl Clone for NsAttributedStringTextHighlightStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAttributedStringTextHighlightStyle {
    /// `AppKit.NSAttributedString.TextHighlightStyle.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", module = "AppKit"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsAttributedStringTextHighlightStyle {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextHighlightStyle.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", module = "AppKit")
    )]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAttributedStringTextHighlightStyle {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextHighlightStyle.default`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "default", module = "AppKit")
    )]
    pub fn default(platform: Platform) -> NsAttributedStringTextHighlightStyle {
        platform.never()
    }
}

/// `Foundation.NSAttributedString.TextLayoutSectionKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSAttributedString.TextLayoutSectionKey")
)]
pub struct NsAttributedStringTextLayoutSectionKey {
    pub(crate) absent: Absent,
}

impl Clone for NsAttributedStringTextLayoutSectionKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAttributedStringTextLayoutSectionKey {
    /// `AppKit.NSAttributedString.TextLayoutSectionKey.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", module = "AppKit")
    )]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAttributedStringTextLayoutSectionKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextLayoutSectionKey.orientation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "orientation", module = "AppKit")
    )]
    pub fn orientation(platform: Platform) -> NsAttributedStringTextLayoutSectionKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextLayoutSectionKey.range`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "range", module = "AppKit")
    )]
    pub fn range(platform: Platform) -> NsAttributedStringTextLayoutSectionKey {
        platform.never()
    }
}

/// `AppKit.NSBezierPath`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSBezierPath"))]
pub struct NsBezierPath {
    pub(crate) absent: Absent,
}

impl Clone for NsBezierPath {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsBezierPath {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSBezierPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsBezierPath> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsBezierPath) -> bool {
        let _ = other;
        match self.absent {}
    }
}
