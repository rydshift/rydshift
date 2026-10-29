// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMutableParagraphStyle {
    /// `AppKit.NSMutableParagraphStyle.paragraphSpacingBefore`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paragraphSpacingBefore"))]
    pub fn paragraph_spacing_before(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSMutableParagraphStyle.paragraphSpacingBefore`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "paragraphSpacingBefore", set)
    )]
    pub fn set_paragraph_spacing_before(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMutableParagraphStyle.hyphenationFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hyphenationFactor"))]
    pub fn hyphenation_factor(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `AppKit.NSMutableParagraphStyle.hyphenationFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hyphenationFactor", set))]
    pub fn set_hyphenation_factor(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMutableParagraphStyle.usesDefaultHyphenation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesDefaultHyphenation"))]
    pub fn uses_default_hyphenation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMutableParagraphStyle.usesDefaultHyphenation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesDefaultHyphenation", set)
    )]
    pub fn set_uses_default_hyphenation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMutableParagraphStyle.tabStops`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabStops"))]
    pub fn tab_stops(&self) -> Option<Vec<NsTextTab>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMutableParagraphStyle.tabStops`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabStops", set))]
    pub fn set_tab_stops(&self, value: Option<&[&NsTextTab]>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMutableParagraphStyle.defaultTabInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultTabInterval"))]
    pub fn default_tab_interval(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSMutableParagraphStyle.defaultTabInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultTabInterval", set))]
    pub fn set_default_tab_interval(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl NsMutableParagraphStyle {
    /// `AppKit.NSMutableParagraphStyle.allowsDefaultTighteningForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDefaultTighteningForTruncation")
    )]
    pub fn allows_default_tightening_for_truncation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMutableParagraphStyle.allowsDefaultTighteningForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDefaultTighteningForTruncation", set)
    )]
    pub fn set_allows_default_tightening_for_truncation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMutableParagraphStyle.lineBreakStrategy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakStrategy"))]
    pub fn line_break_strategy(&self) -> NsParagraphStyleLineBreakStrategy {
        match self.absent {}
    }

    /// Sets `AppKit.NSMutableParagraphStyle.lineBreakStrategy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakStrategy", set))]
    pub fn set_line_break_strategy(&self, value: NsParagraphStyleLineBreakStrategy) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMutableParagraphStyle.textLists`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLists"))]
    pub fn text_lists(&self) -> Vec<NsTextList> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMutableParagraphStyle.textLists`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLists", set))]
    pub fn set_text_lists(&self, value: &[&NsTextList]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMutableParagraphStyle.addTabStop(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addTabStop(_:)"))]
    pub fn add_tab_stop(&self, an_object: &NsTextTab) {
        let _ = an_object;
        match self.absent {}
    }

    /// `AppKit.NSMutableParagraphStyle.removeTabStop(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeTabStop(_:)"))]
    pub fn remove_tab_stop(&self, an_object: &NsTextTab) {
        let _ = an_object;
        match self.absent {}
    }

    /// `AppKit.NSMutableParagraphStyle.setParagraphStyle(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setParagraphStyle(_:)"))]
    pub fn set_paragraph_style(&self, obj: &NsParagraphStyle) {
        let _ = obj;
        match self.absent {}
    }

    /// `AppKit.NSMutableParagraphStyle.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> NsTextAlignment {
        match self.absent {}
    }
}

impl NsMutableParagraphStyle {
    /// Sets `AppKit.NSMutableParagraphStyle.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&self, value: NsTextAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMutableParagraphStyle.tighteningFactorForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "tighteningFactorForTruncation")
    )]
    pub fn tightening_factor_for_truncation(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `AppKit.NSMutableParagraphStyle.tighteningFactorForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "tighteningFactorForTruncation", set)
    )]
    pub fn set_tightening_factor_for_truncation(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMutableParagraphStyle.textBlocks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textBlocks"))]
    pub fn text_blocks(&self) -> Vec<NsTextBlock> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMutableParagraphStyle.textBlocks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textBlocks", set))]
    pub fn set_text_blocks(&self, value: &[&NsTextBlock]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMutableParagraphStyle.headerLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerLevel"))]
    pub fn header_level(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSMutableParagraphStyle.headerLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerLevel", set))]
    pub fn set_header_level(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMutableParagraphStyle.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsMutableParagraphStyle> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSMutableParagraphStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMutableParagraphStyle {
        platform.never()
    }
}
