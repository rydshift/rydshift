// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsTypesetter {
    /// `AppKit.NSTypesetter.setHardInvalidation(_:forGlyphRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setHardInvalidation(_:forGlyphRange:)")
    )]
    pub fn set_hard_invalidation(&self, flag: bool, glyph_range: NsRange) {
        let _ = (flag, glyph_range);
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.layoutCharacters(in:for:maximumNumberOfLineFragments:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "layoutCharacters(in:for:maximumNumberOfLineFragments:)")
    )]
    pub fn layout_characters(
        &self,
        character_range: NsRange,
        layout_manager: &NsLayoutManager,
        max_num_lines: isize,
    ) -> NsRange {
        let _ = (character_range, layout_manager, max_num_lines);
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.baselineOffset(in:glyphIndex:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "baselineOffset(in:glyphIndex:)")
    )]
    pub fn baseline_offset(&self, layout_mgr: &NsLayoutManager, glyph_index: isize) -> f64 {
        let _ = (layout_mgr, glyph_index);
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.sharedSystemTypesetter`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sharedSystemTypesetter")
    )]
    pub fn shared_system_typesetter(platform: Platform) -> NsTypesetter {
        platform.never()
    }

    /// `AppKit.NSTypesetter.defaultTypesetterBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultTypesetterBehavior")
    )]
    pub fn default_typesetter_behavior(platform: Platform) -> NsLayoutManagerTypesetterBehavior {
        platform.never()
    }

    /// `AppKit.NSTypesetter.shouldBreakLine(byWordBeforeCharacterAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "shouldBreakLine(byWordBeforeCharacterAt:)")
    )]
    pub fn should_break_line_by_word_before_character_at(&self, char_index: isize) -> bool {
        let _ = char_index;
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.shouldBreakLine(byHyphenatingBeforeCharacterAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "shouldBreakLine(byHyphenatingBeforeCharacterAt:)")
    )]
    pub fn should_break_line_by_hyphenating_before_character_at(&self, char_index: isize) -> bool {
        let _ = char_index;
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.hyphenationFactor(forGlyphAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "hyphenationFactor(forGlyphAt:)")
    )]
    pub fn hyphenation_factor_for_glyph_at(&self, glyph_index: isize) -> f32 {
        let _ = glyph_index;
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.boundingBox(forControlGlyphAt:for:proposedLineFragment:glyphPosition:characterIndex:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "boundingBox(forControlGlyphAt:for:proposedLineFragment:glyphPosition:characterIndex:)"
        )
    )]
    pub fn bounding_box(
        &self,
        glyph_index: isize,
        text_container: &NsTextContainer,
        proposed_rect: CgRect,
        glyph_position: CgPoint,
        char_index: isize,
    ) -> CgRect {
        let _ = (
            glyph_index,
            text_container,
            proposed_rect,
            glyph_position,
            char_index,
        );
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.setLineFragmentRect(_:forGlyphRange:usedRect:baselineOffset:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "setLineFragmentRect(_:forGlyphRange:usedRect:baselineOffset:)"
        )
    )]
    pub fn set_line_fragment_rect(
        &self,
        fragment_rect: CgRect,
        glyph_range: NsRange,
        used_rect: CgRect,
        baseline_offset: f64,
    ) {
        let _ = (fragment_rect, glyph_range, used_rect, baseline_offset);
        match self.absent {}
    }
}
