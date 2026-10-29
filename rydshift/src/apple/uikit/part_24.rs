// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMutableParagraphStyle {
    /// Sets `UIKit.NSMutableParagraphStyle.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&self, value: NsTextAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsMutableParagraphStyle> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.NSMutableParagraphStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMutableParagraphStyle {
        platform.never()
    }
}

/// `UIKit.NSParagraphStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSParagraphStyle"))]
pub struct NsParagraphStyle {
    pub(crate) absent: Absent,
}

impl Clone for NsParagraphStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsParagraphStyle {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSParagraphStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsParagraphStyle> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsParagraphStyle) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsParagraphStyle {
    /// `UIKit.NSParagraphStyle.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> NsParagraphStyle {
        platform.never()
    }

    /// `UIKit.NSParagraphStyle.defaultWritingDirection(forLanguage:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "defaultWritingDirection(forLanguage:)")
    )]
    pub fn default_writing_direction(
        platform: Platform,
        language_name: Option<&str>,
    ) -> NsWritingDirection {
        let _ = language_name;
        platform.never()
    }

    /// `UIKit.NSParagraphStyle.lineSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineSpacing"))]
    pub fn line_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.NSParagraphStyle.paragraphSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paragraphSpacing"))]
    pub fn paragraph_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.NSParagraphStyle.headIndent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headIndent"))]
    pub fn head_indent(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.NSParagraphStyle.tailIndent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tailIndent"))]
    pub fn tail_indent(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.NSParagraphStyle.firstLineHeadIndent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstLineHeadIndent"))]
    pub fn first_line_head_indent(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.NSParagraphStyle.minimumLineHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumLineHeight"))]
    pub fn minimum_line_height(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.NSParagraphStyle.maximumLineHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumLineHeight"))]
    pub fn maximum_line_height(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.NSParagraphStyle.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode"))]
    pub fn line_break_mode(&self) -> NsLineBreakMode {
        match self.absent {}
    }
}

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
