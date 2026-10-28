// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsParagraphStyle {
    /// `AppKit.NSParagraphStyle.baseWritingDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseWritingDirection"))]
    pub fn base_writing_direction(&self) -> NsWritingDirection {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.lineHeightMultiple`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineHeightMultiple"))]
    pub fn line_height_multiple(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.paragraphSpacingBefore`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paragraphSpacingBefore"))]
    pub fn paragraph_spacing_before(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.hyphenationFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hyphenationFactor"))]
    pub fn hyphenation_factor(&self) -> f32 {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.usesDefaultHyphenation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesDefaultHyphenation"))]
    pub fn uses_default_hyphenation(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.tabStops`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabStops"))]
    pub fn tab_stops(&self) -> Vec<NsTextTab> {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.defaultTabInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultTabInterval"))]
    pub fn default_tab_interval(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.textLists`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLists"))]
    pub fn text_lists(&self) -> Vec<NsTextList> {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.allowsDefaultTighteningForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDefaultTighteningForTruncation")
    )]
    pub fn allows_default_tightening_for_truncation(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.lineBreakStrategy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakStrategy"))]
    pub fn line_break_strategy(&self) -> NsParagraphStyleLineBreakStrategy {
        match self.absent {}
    }
}

impl NsParagraphStyle {
    /// `AppKit.NSParagraphStyle.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsParagraphStyle> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSParagraphStyle.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> NsTextAlignment {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.tighteningFactorForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "tighteningFactorForTruncation")
    )]
    pub fn tightening_factor_for_truncation(&self) -> f32 {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.textBlocks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textBlocks"))]
    pub fn text_blocks(&self) -> Vec<NsTextBlock> {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.headerLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerLevel"))]
    pub fn header_level(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsParagraphStyle {
        platform.never()
    }

    /// `AppKit.NSParagraphStyle.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSParagraphStyle.LineBreakStrategy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSParagraphStyle.LineBreakStrategy")
)]
pub struct NsParagraphStyleLineBreakStrategy {
    pub(crate) absent: Absent,
}

impl Clone for NsParagraphStyleLineBreakStrategy {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsParagraphStyleLineBreakStrategy {
    /// `AppKit.NSParagraphStyle.LineBreakStrategy.pushOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pushOut"))]
    pub fn push_out(platform: Platform) -> NsParagraphStyleLineBreakStrategy {
        platform.never()
    }

    /// `AppKit.NSParagraphStyle.LineBreakStrategy.hangulWordPriority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hangulWordPriority"))]
    pub fn hangul_word_priority(platform: Platform) -> NsParagraphStyleLineBreakStrategy {
        platform.never()
    }

    /// `AppKit.NSParagraphStyle.LineBreakStrategy.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> NsParagraphStyleLineBreakStrategy {
        platform.never()
    }
}

/// `AppKit.NSParagraphStyle.TextTabType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSParagraphStyle.TextTabType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsParagraphStyleTextTabType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leftTabStopType"))]
    LeftTabStopType,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rightTabStopType"))]
    RightTabStopType,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "centerTabStopType"))]
    CenterTabStopType,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "decimalTabStopType"))]
    DecimalTabStopType,
}

/// `AppKit.NSPasteboard`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSPasteboard"))]
pub struct NsPasteboard {
    pub(crate) absent: Absent,
}

impl Clone for NsPasteboard {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPasteboard {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPasteboard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPasteboard> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPasteboard) -> bool {
        let _ = other;
        match self.absent {}
    }
}
