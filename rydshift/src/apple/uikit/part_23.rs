// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
}

/// `UIKit.NSParagraphStyle.LineBreakStrategy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.NSParagraphStyle.LineBreakStrategy")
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
    /// `UIKit.NSParagraphStyle.LineBreakStrategy.pushOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pushOut"))]
    pub fn push_out(platform: Platform) -> NsParagraphStyleLineBreakStrategy {
        platform.never()
    }

    /// `UIKit.NSParagraphStyle.LineBreakStrategy.hangulWordPriority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hangulWordPriority"))]
    pub fn hangul_word_priority(platform: Platform) -> NsParagraphStyleLineBreakStrategy {
        platform.never()
    }

    /// `UIKit.NSParagraphStyle.LineBreakStrategy.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> NsParagraphStyleLineBreakStrategy {
        platform.never()
    }
}

/// `UIKit.NSRectAlignment`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.NSRectAlignment"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsRectAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "top"))]
    Top,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "topLeading"))]
    TopLeading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leading"))]
    Leading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottomLeading"))]
    BottomLeading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottom"))]
    Bottom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottomTrailing"))]
    BottomTrailing,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "trailing"))]
    Trailing,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "topTrailing"))]
    TopTrailing,
}
