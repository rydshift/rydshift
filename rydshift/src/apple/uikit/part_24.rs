// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsParagraphStyle {
    /// `UIKit.NSParagraphStyle.baseWritingDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseWritingDirection"))]
    pub fn base_writing_direction(&self) -> NsWritingDirection {
        match self.absent {}
    }

    /// `UIKit.NSParagraphStyle.lineHeightMultiple`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineHeightMultiple"))]
    pub fn line_height_multiple(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.NSParagraphStyle.paragraphSpacingBefore`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paragraphSpacingBefore"))]
    pub fn paragraph_spacing_before(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.NSParagraphStyle.hyphenationFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hyphenationFactor"))]
    pub fn hyphenation_factor(&self) -> f32 {
        match self.absent {}
    }

    /// `UIKit.NSParagraphStyle.usesDefaultHyphenation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesDefaultHyphenation"))]
    pub fn uses_default_hyphenation(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.NSParagraphStyle.tabStops`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabStops"))]
    pub fn tab_stops(&self) -> Vec<NsTextTab> {
        match self.absent {}
    }

    /// `UIKit.NSParagraphStyle.defaultTabInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultTabInterval"))]
    pub fn default_tab_interval(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.NSParagraphStyle.textLists`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLists"))]
    pub fn text_lists(&self) -> Vec<NsTextList> {
        match self.absent {}
    }

    /// `UIKit.NSParagraphStyle.allowsDefaultTighteningForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDefaultTighteningForTruncation")
    )]
    pub fn allows_default_tightening_for_truncation(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.NSParagraphStyle.lineBreakStrategy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakStrategy"))]
    pub fn line_break_strategy(&self) -> NsParagraphStyleLineBreakStrategy {
        match self.absent {}
    }
}

impl NsParagraphStyle {
    /// `UIKit.NSParagraphStyle.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsParagraphStyle> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.NSParagraphStyle.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> NsTextAlignment {
        match self.absent {}
    }

    /// `UIKit.NSParagraphStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsParagraphStyle {
        platform.never()
    }

    /// `UIKit.NSParagraphStyle.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.NSParagraphStyle.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.NSParagraphStyle.LineBreakStrategy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSParagraphStyle.LineBreakStrategy", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsParagraphStyleLineBreakStrategy(pub usize);

impl std::ops::BitOr for NsParagraphStyleLineBreakStrategy {
    type Output = NsParagraphStyleLineBreakStrategy;

    fn bitor(self, other: NsParagraphStyleLineBreakStrategy) -> NsParagraphStyleLineBreakStrategy {
        NsParagraphStyleLineBreakStrategy(self.0 | other.0)
    }
}

impl NsParagraphStyleLineBreakStrategy {
    /// `UIKit.NSParagraphStyle.LineBreakStrategy.pushOut`.
    pub const PUSH_OUT: NsParagraphStyleLineBreakStrategy = NsParagraphStyleLineBreakStrategy(1);

    /// `UIKit.NSParagraphStyle.LineBreakStrategy.hangulWordPriority`.
    pub const HANGUL_WORD_PRIORITY: NsParagraphStyleLineBreakStrategy =
        NsParagraphStyleLineBreakStrategy(2);

    /// `UIKit.NSParagraphStyle.LineBreakStrategy.standard`.
    pub const STANDARD: NsParagraphStyleLineBreakStrategy =
        NsParagraphStyleLineBreakStrategy(65535);
}

/// `UIKit.NSRectAlignment`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.NSRectAlignment"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsRectAlignment(pub isize);

impl NsRectAlignment {
    /// `UIKit.NSRectAlignment.none`.
    pub const NONE: NsRectAlignment = NsRectAlignment(0);

    /// `UIKit.NSRectAlignment.top`.
    pub const TOP: NsRectAlignment = NsRectAlignment(1);

    /// `UIKit.NSRectAlignment.topLeading`.
    pub const TOP_LEADING: NsRectAlignment = NsRectAlignment(2);

    /// `UIKit.NSRectAlignment.leading`.
    pub const LEADING: NsRectAlignment = NsRectAlignment(3);

    /// `UIKit.NSRectAlignment.bottomLeading`.
    pub const BOTTOM_LEADING: NsRectAlignment = NsRectAlignment(4);

    /// `UIKit.NSRectAlignment.bottom`.
    pub const BOTTOM: NsRectAlignment = NsRectAlignment(5);

    /// `UIKit.NSRectAlignment.bottomTrailing`.
    pub const BOTTOM_TRAILING: NsRectAlignment = NsRectAlignment(6);

    /// `UIKit.NSRectAlignment.trailing`.
    pub const TRAILING: NsRectAlignment = NsRectAlignment(7);

    /// `UIKit.NSRectAlignment.topTrailing`.
    pub const TOP_TRAILING: NsRectAlignment = NsRectAlignment(8);
}

/// `UIKit.NSShadow`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSShadow"))]
pub struct NsShadow {
    pub(crate) absent: Absent,
}

impl Clone for NsShadow {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsShadow {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSShadow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsShadow> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsShadow) -> bool {
        let _ = other;
        match self.absent {}
    }
}
