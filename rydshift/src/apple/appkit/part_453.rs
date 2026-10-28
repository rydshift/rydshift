// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsTypesetter {
    /// `AppKit.NSTypesetter.endParagraph()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endParagraph()"))]
    pub fn end_paragraph(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.beginLine(withGlyphAt:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginLine(withGlyphAt:)"))]
    pub fn begin_line(&self, glyph_index: isize) {
        let _ = glyph_index;
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.endLine(withGlyphRange:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endLine(withGlyphRange:)"))]
    pub fn end_line(&self, line_glyph_range: NsRange) {
        let _ = line_glyph_range;
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.lineSpacing(afterGlyphAt:withProposedLineFragmentRect:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "lineSpacing(afterGlyphAt:withProposedLineFragmentRect:)")
    )]
    pub fn line_spacing(&self, glyph_index: isize, rect: CgRect) -> f64 {
        let _ = (glyph_index, rect);
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.paragraphSpacing(beforeGlyphAt:withProposedLineFragmentRect:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "paragraphSpacing(beforeGlyphAt:withProposedLineFragmentRect:)"
        )
    )]
    pub fn paragraph_spacing_before_glyph_at_with_proposed_line_fragment_rect(
        &self,
        glyph_index: isize,
        rect: CgRect,
    ) -> f64 {
        let _ = (glyph_index, rect);
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.paragraphSpacing(afterGlyphAt:withProposedLineFragmentRect:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "paragraphSpacing(afterGlyphAt:withProposedLineFragmentRect:)"
        )
    )]
    pub fn paragraph_spacing_after_glyph_at_with_proposed_line_fragment_rect(
        &self,
        glyph_index: isize,
        rect: CgRect,
    ) -> f64 {
        let _ = (glyph_index, rect);
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.layoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutManager"))]
    pub fn layout_manager(&self) -> Option<NsLayoutManager> {
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.textContainers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContainers"))]
    pub fn text_containers(&self) -> Option<NsArray> {
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.currentTextContainer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentTextContainer"))]
    pub fn current_text_container(&self) -> Option<NsTextContainer> {
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.currentParagraphStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentParagraphStyle"))]
    pub fn current_paragraph_style(&self) -> Option<NsParagraphStyle> {
        match self.absent {}
    }
}
