// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAttributedStringDocumentType {
    /// `UIKit.NSAttributedString.DocumentType.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", module = "UIKit"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsAttributedStringDocumentType {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentType.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", module = "UIKit")
    )]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsAttributedStringDocumentType {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentType.plain`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "plain", module = "UIKit")
    )]
    pub fn plain(platform: Platform) -> NsAttributedStringDocumentType {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentType.rtf`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "rtf", module = "UIKit")
    )]
    pub fn rtf(platform: Platform) -> NsAttributedStringDocumentType {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentType.rtfd`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "rtfd", module = "UIKit")
    )]
    pub fn rtfd(platform: Platform) -> NsAttributedStringDocumentType {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentType.html`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "html", module = "UIKit")
    )]
    pub fn html(platform: Platform) -> NsAttributedStringDocumentType {
        platform.never()
    }
}

/// `Foundation.NSAttributedString.TextEffectStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSAttributedString.TextEffectStyle")
)]
pub struct NsAttributedStringTextEffectStyle {
    pub(crate) absent: Absent,
}

impl Clone for NsAttributedStringTextEffectStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAttributedStringTextEffectStyle {
    /// `UIKit.NSAttributedString.TextEffectStyle.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", module = "UIKit")
    )]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAttributedStringTextEffectStyle {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.NSAttributedString.TextEffectStyle.letterpressStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "letterpressStyle", module = "UIKit")
    )]
    pub fn letterpress_style(platform: Platform) -> NsAttributedStringTextEffectStyle {
        platform.never()
    }
}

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
    /// `UIKit.NSAttributedString.TextHighlightColorScheme.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", module = "UIKit"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsAttributedStringTextHighlightColorScheme {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.NSAttributedString.TextHighlightColorScheme.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", module = "UIKit")
    )]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAttributedStringTextHighlightColorScheme {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.NSAttributedString.TextHighlightColorScheme.default`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "default", module = "UIKit")
    )]
    pub fn default(platform: Platform) -> NsAttributedStringTextHighlightColorScheme {
        platform.never()
    }

    /// `UIKit.NSAttributedString.TextHighlightColorScheme.purple`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "purple", module = "UIKit")
    )]
    pub fn purple(platform: Platform) -> NsAttributedStringTextHighlightColorScheme {
        platform.never()
    }

    /// `UIKit.NSAttributedString.TextHighlightColorScheme.pink`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "pink", module = "UIKit")
    )]
    pub fn pink(platform: Platform) -> NsAttributedStringTextHighlightColorScheme {
        platform.never()
    }

    /// `UIKit.NSAttributedString.TextHighlightColorScheme.orange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "orange", module = "UIKit")
    )]
    pub fn orange(platform: Platform) -> NsAttributedStringTextHighlightColorScheme {
        platform.never()
    }

    /// `UIKit.NSAttributedString.TextHighlightColorScheme.mint`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "mint", module = "UIKit")
    )]
    pub fn mint(platform: Platform) -> NsAttributedStringTextHighlightColorScheme {
        platform.never()
    }

    /// `UIKit.NSAttributedString.TextHighlightColorScheme.blue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "blue", module = "UIKit")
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
    /// `UIKit.NSAttributedString.TextHighlightStyle.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", module = "UIKit"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsAttributedStringTextHighlightStyle {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.NSAttributedString.TextHighlightStyle.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", module = "UIKit")
    )]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAttributedStringTextHighlightStyle {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.NSAttributedString.TextHighlightStyle.default`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "default", module = "UIKit")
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
