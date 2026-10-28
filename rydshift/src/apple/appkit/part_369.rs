// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTypesetter {
    /// `AppKit.NSTypesetter.usesFontLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFontLeading"))]
    pub fn uses_font_leading(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTypesetter.usesFontLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFontLeading", set))]
    pub fn set_uses_font_leading(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.typesetterBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "typesetterBehavior"))]
    pub fn typesetter_behavior(&self) -> NsLayoutManagerTypesetterBehavior {
        match self.absent {}
    }

    /// Sets `AppKit.NSTypesetter.typesetterBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "typesetterBehavior", set))]
    pub fn set_typesetter_behavior(&self, value: NsLayoutManagerTypesetterBehavior) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.hyphenationFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hyphenationFactor"))]
    pub fn hyphenation_factor(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `AppKit.NSTypesetter.hyphenationFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hyphenationFactor", set))]
    pub fn set_hyphenation_factor(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.lineFragmentPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineFragmentPadding"))]
    pub fn line_fragment_padding(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSTypesetter.lineFragmentPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineFragmentPadding", set))]
    pub fn set_line_fragment_padding(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.substituteFont(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "substituteFont(for:)"))]
    pub fn substitute_font(&self, original_font: &NsFont) -> NsFont {
        let _ = original_font;
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.textTab(forGlyphLocation:writingDirection:maxLocation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textTab(forGlyphLocation:writingDirection:maxLocation:)")
    )]
    pub fn text_tab(
        &self,
        glyph_location: f64,
        direction: NsWritingDirection,
        max_location: f64,
    ) -> Option<NsTextTab> {
        let _ = (glyph_location, direction, max_location);
        match self.absent {}
    }
}

impl NsTypesetter {
    /// `AppKit.NSTypesetter.bidiProcessingEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bidiProcessingEnabled"))]
    pub fn bidi_processing_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTypesetter.bidiProcessingEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "bidiProcessingEnabled", set)
    )]
    pub fn set_bidi_processing_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.attributedString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedString"))]
    pub fn attributed_string(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTypesetter.attributedString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedString", set))]
    pub fn set_attributed_string(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.setParagraphGlyphRange(_:separatorGlyphRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setParagraphGlyphRange(_:separatorGlyphRange:)")
    )]
    pub fn set_paragraph_glyph_range(
        &self,
        paragraph_range: NsRange,
        paragraph_separator_range: NsRange,
    ) {
        let _ = (paragraph_range, paragraph_separator_range);
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.paragraphGlyphRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paragraphGlyphRange"))]
    pub fn paragraph_glyph_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.paragraphSeparatorGlyphRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "paragraphSeparatorGlyphRange")
    )]
    pub fn paragraph_separator_glyph_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.paragraphCharacterRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paragraphCharacterRange"))]
    pub fn paragraph_character_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.paragraphSeparatorCharacterRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "paragraphSeparatorCharacterRange")
    )]
    pub fn paragraph_separator_character_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.beginParagraph()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginParagraph()"))]
    pub fn begin_paragraph(&self) {
        match self.absent {}
    }
}
