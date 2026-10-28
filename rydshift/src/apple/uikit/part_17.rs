// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLayoutManager {
    /// Sets `UIKit.NSLayoutManager.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsLayoutManagerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.showsInvisibleCharacters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsInvisibleCharacters"))]
    pub fn shows_invisible_characters(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSLayoutManager.showsInvisibleCharacters`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsInvisibleCharacters", set)
    )]
    pub fn set_shows_invisible_characters(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.showsControlCharacters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsControlCharacters"))]
    pub fn shows_control_characters(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSLayoutManager.showsControlCharacters`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsControlCharacters", set)
    )]
    pub fn set_shows_control_characters(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.usesFontLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFontLeading"))]
    pub fn uses_font_leading(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSLayoutManager.usesFontLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFontLeading", set))]
    pub fn set_uses_font_leading(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.allowsNonContiguousLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsNonContiguousLayout"))]
    pub fn allows_non_contiguous_layout(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSLayoutManager.allowsNonContiguousLayout`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsNonContiguousLayout", set)
    )]
    pub fn set_allows_non_contiguous_layout(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.hasNonContiguousLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasNonContiguousLayout"))]
    pub fn has_non_contiguous_layout(&self) -> bool {
        match self.absent {}
    }
}

impl NsLayoutManager {
    /// `UIKit.NSLayoutManager.limitsLayoutForSuspiciousContents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "limitsLayoutForSuspiciousContents")
    )]
    pub fn limits_layout_for_suspicious_contents(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSLayoutManager.limitsLayoutForSuspiciousContents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "limitsLayoutForSuspiciousContents", set)
    )]
    pub fn set_limits_layout_for_suspicious_contents(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.usesDefaultHyphenation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesDefaultHyphenation"))]
    pub fn uses_default_hyphenation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSLayoutManager.usesDefaultHyphenation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesDefaultHyphenation", set)
    )]
    pub fn set_uses_default_hyphenation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.invalidateDisplay(forCharacterRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidateDisplay(forCharacterRange:)")
    )]
    pub fn invalidate_display_for_character_range(&self, char_range: NsRange) {
        let _ = char_range;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.invalidateDisplay(forGlyphRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidateDisplay(forGlyphRange:)")
    )]
    pub fn invalidate_display_for_glyph_range(&self, glyph_range: NsRange) {
        let _ = glyph_range;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.processEditing(for:edited:range:changeInLength:invalidatedRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "processEditing(for:edited:range:changeInLength:invalidatedRange:)"
        )
    )]
    pub fn process_editing(
        &self,
        text_storage: &NsTextStorage,
        edit_mask: NsTextStorageEditActions,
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

    /// `UIKit.NSLayoutManager.ensureGlyphs(forCharacterRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "ensureGlyphs(forCharacterRange:)")
    )]
    pub fn ensure_glyphs_for_character_range(&self, char_range: NsRange) {
        let _ = char_range;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.ensureGlyphs(forGlyphRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "ensureGlyphs(forGlyphRange:)")
    )]
    pub fn ensure_glyphs_for_glyph_range(&self, glyph_range: NsRange) {
        let _ = glyph_range;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.ensureLayout(forCharacterRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "ensureLayout(forCharacterRange:)")
    )]
    pub fn ensure_layout_for_character_range(&self, char_range: NsRange) {
        let _ = char_range;
        match self.absent {}
    }
}
