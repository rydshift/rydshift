// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLayoutManager {
    /// `AppKit.NSLayoutManager.typesetterBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "typesetterBehavior"))]
    pub fn typesetter_behavior(&self) -> NsLayoutManagerTypesetterBehavior {
        match self.absent {}
    }

    /// Sets `AppKit.NSLayoutManager.typesetterBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "typesetterBehavior", set))]
    pub fn set_typesetter_behavior(&self, value: NsLayoutManagerTypesetterBehavior) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.invalidateDisplay(forCharacterRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidateDisplay(forCharacterRange:)")
    )]
    pub fn invalidate_display_for_character_range(&self, char_range: NsRange) {
        let _ = char_range;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.invalidateDisplay(forGlyphRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidateDisplay(forGlyphRange:)")
    )]
    pub fn invalidate_display_for_glyph_range(&self, glyph_range: NsRange) {
        let _ = glyph_range;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.processEditing(for:edited:range:changeInLength:invalidatedRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "processEditing(for:edited:range:changeInLength:invalidatedRange:)"
        )
    )]
    pub fn process_editing(
        &self,
        text_storage: &NsTextStorage,
        edit_mask: &NsTextStorageEditActions,
        new_char_range: NsRange,
        delta: isize,
        invalidated_char_range: NsRange,
    ) {
        let _ = (
            text_storage,
            edit_mask,
            new_char_range,
            delta,
            invalidated_char_range,
        );
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.ensureGlyphs(forCharacterRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "ensureGlyphs(forCharacterRange:)")
    )]
    pub fn ensure_glyphs_for_character_range(&self, char_range: NsRange) {
        let _ = char_range;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.ensureGlyphs(forGlyphRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "ensureGlyphs(forGlyphRange:)")
    )]
    pub fn ensure_glyphs_for_glyph_range(&self, glyph_range: NsRange) {
        let _ = glyph_range;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.ensureLayout(forCharacterRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "ensureLayout(forCharacterRange:)")
    )]
    pub fn ensure_layout_for_character_range(&self, char_range: NsRange) {
        let _ = char_range;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.ensureLayout(forGlyphRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "ensureLayout(forGlyphRange:)")
    )]
    pub fn ensure_layout_for_glyph_range(&self, glyph_range: NsRange) {
        let _ = glyph_range;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.ensureLayout(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "ensureLayout(for:)"))]
    pub fn ensure_layout_for(&self, container: &NsTextContainer) {
        let _ = container;
        match self.absent {}
    }
}

impl NsLayoutManager {
    /// `AppKit.NSLayoutManager.ensureLayout(forBoundingRect:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "ensureLayout(forBoundingRect:in:)")
    )]
    pub fn ensure_layout_for_bounding_rect_in(&self, bounds: CgRect, container: &NsTextContainer) {
        let _ = (bounds, container);
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.numberOfGlyphs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfGlyphs"))]
    pub fn number_of_glyphs(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.cgGlyph(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cgGlyph(at:)"))]
    pub fn cg_glyph(&self, glyph_index: isize) -> u16 {
        let _ = glyph_index;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.isValidGlyphIndex(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isValidGlyphIndex(_:)"))]
    pub fn is_valid_glyph_index(&self, glyph_index: isize) -> bool {
        let _ = glyph_index;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.propertyForGlyph(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "propertyForGlyph(at:)"))]
    pub fn property_for_glyph(&self, glyph_index: isize) -> NsLayoutManagerGlyphProperty {
        let _ = glyph_index;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.characterIndexForGlyph(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "characterIndexForGlyph(at:)"))]
    pub fn character_index_for_glyph(&self, glyph_index: isize) -> isize {
        let _ = glyph_index;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.glyphIndexForCharacter(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "glyphIndexForCharacter(at:)"))]
    pub fn glyph_index_for_character(&self, char_index: isize) -> isize {
        let _ = char_index;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.setTextContainer(_:forGlyphRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setTextContainer(_:forGlyphRange:)")
    )]
    pub fn set_text_container(&self, container: &NsTextContainer, glyph_range: NsRange) {
        let _ = (container, glyph_range);
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.setLineFragmentRect(_:forGlyphRange:usedRect:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setLineFragmentRect(_:forGlyphRange:usedRect:)")
    )]
    pub fn set_line_fragment_rect(
        &self,
        fragment_rect: CgRect,
        glyph_range: NsRange,
        used_rect: CgRect,
    ) {
        let _ = (fragment_rect, glyph_range, used_rect);
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.setExtraLineFragmentRect(_:usedRect:textContainer:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setExtraLineFragmentRect(_:usedRect:textContainer:)")
    )]
    pub fn set_extra_line_fragment_rect(
        &self,
        fragment_rect: CgRect,
        used_rect: CgRect,
        container: &NsTextContainer,
    ) {
        let _ = (fragment_rect, used_rect, container);
        match self.absent {}
    }
}
