// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMutableParagraphStyle {
    /// `UIKit.NSMutableParagraphStyle.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode"))]
    pub fn line_break_mode(&self) -> NsLineBreakMode {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode", set))]
    pub fn set_line_break_mode(&self, value: NsLineBreakMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.minimumLineHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumLineHeight"))]
    pub fn minimum_line_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.minimumLineHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumLineHeight", set))]
    pub fn set_minimum_line_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.maximumLineHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumLineHeight"))]
    pub fn maximum_line_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.maximumLineHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumLineHeight", set))]
    pub fn set_maximum_line_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.baseWritingDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseWritingDirection"))]
    pub fn base_writing_direction(&self) -> NsWritingDirection {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.baseWritingDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseWritingDirection", set))]
    pub fn set_base_writing_direction(&self, value: NsWritingDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.lineHeightMultiple`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineHeightMultiple"))]
    pub fn line_height_multiple(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.lineHeightMultiple`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineHeightMultiple", set))]
    pub fn set_line_height_multiple(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl NsMutableParagraphStyle {
    /// `UIKit.NSMutableParagraphStyle.paragraphSpacingBefore`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paragraphSpacingBefore"))]
    pub fn paragraph_spacing_before(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.paragraphSpacingBefore`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "paragraphSpacingBefore", set)
    )]
    pub fn set_paragraph_spacing_before(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.hyphenationFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hyphenationFactor"))]
    pub fn hyphenation_factor(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.hyphenationFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hyphenationFactor", set))]
    pub fn set_hyphenation_factor(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.usesDefaultHyphenation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesDefaultHyphenation"))]
    pub fn uses_default_hyphenation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.usesDefaultHyphenation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesDefaultHyphenation", set)
    )]
    pub fn set_uses_default_hyphenation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.tabStops`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabStops"))]
    pub fn tab_stops(&self) -> Option<Vec<NsTextTab>> {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.tabStops`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabStops", set))]
    pub fn set_tab_stops(&self, value: Option<&[&NsTextTab]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.defaultTabInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultTabInterval"))]
    pub fn default_tab_interval(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.defaultTabInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultTabInterval", set))]
    pub fn set_default_tab_interval(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl NsMutableParagraphStyle {
    /// `UIKit.NSMutableParagraphStyle.allowsDefaultTighteningForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDefaultTighteningForTruncation")
    )]
    pub fn allows_default_tightening_for_truncation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.allowsDefaultTighteningForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDefaultTighteningForTruncation", set)
    )]
    pub fn set_allows_default_tightening_for_truncation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.lineBreakStrategy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakStrategy"))]
    pub fn line_break_strategy(&self) -> NsParagraphStyleLineBreakStrategy {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.lineBreakStrategy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakStrategy", set))]
    pub fn set_line_break_strategy(&self, value: NsParagraphStyleLineBreakStrategy) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.textLists`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLists"))]
    pub fn text_lists(&self) -> Vec<NsTextList> {
        match self.absent {}
    }

    /// Sets `UIKit.NSMutableParagraphStyle.textLists`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLists", set))]
    pub fn set_text_lists(&self, value: &[&NsTextList]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.addTabStop(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addTabStop(_:)"))]
    pub fn add_tab_stop(&self, an_object: &NsTextTab) {
        let _ = an_object;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.removeTabStop(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeTabStop(_:)"))]
    pub fn remove_tab_stop(&self, an_object: &NsTextTab) {
        let _ = an_object;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.setParagraphStyle(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setParagraphStyle(_:)"))]
    pub fn set_paragraph_style(&self, obj: &NsParagraphStyle) {
        let _ = obj;
        match self.absent {}
    }

    /// `UIKit.NSMutableParagraphStyle.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> NsTextAlignment {
        match self.absent {}
    }
}
