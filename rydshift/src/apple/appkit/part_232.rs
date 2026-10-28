// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLayoutManager {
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

    /// `AppKit.NSLayoutManager.setLocation(_:forStartOfGlyphRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setLocation(_:forStartOfGlyphRange:)")
    )]
    pub fn set_location(&self, location: CgPoint, glyph_range: NsRange) {
        let _ = (location, glyph_range);
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.setNotShownAttribute(_:forGlyphAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNotShownAttribute(_:forGlyphAt:)")
    )]
    pub fn set_not_shown_attribute(&self, flag: bool, glyph_index: isize) {
        let _ = (flag, glyph_index);
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.setDrawsOutsideLineFragment(_:forGlyphAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setDrawsOutsideLineFragment(_:forGlyphAt:)")
    )]
    pub fn set_draws_outside_line_fragment(&self, flag: bool, glyph_index: isize) {
        let _ = (flag, glyph_index);
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.setAttachmentSize(_:forGlyphRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAttachmentSize(_:forGlyphRange:)")
    )]
    pub fn set_attachment_size(&self, attachment_size: CgSize, glyph_range: NsRange) {
        let _ = (attachment_size, glyph_range);
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.firstUnlaidCharacterIndex()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "firstUnlaidCharacterIndex()"))]
    pub fn first_unlaid_character_index(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.firstUnlaidGlyphIndex()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "firstUnlaidGlyphIndex()"))]
    pub fn first_unlaid_glyph_index(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.usedRect(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "usedRect(for:)"))]
    pub fn used_rect(&self, container: &NsTextContainer) -> CgRect {
        let _ = container;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.extraLineFragmentRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "extraLineFragmentRect"))]
    pub fn extra_line_fragment_rect(&self) -> CgRect {
        match self.absent {}
    }
}

impl NsLayoutManager {
    /// `AppKit.NSLayoutManager.extraLineFragmentUsedRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "extraLineFragmentUsedRect"))]
    pub fn extra_line_fragment_used_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.extraLineFragmentTextContainer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "extraLineFragmentTextContainer")
    )]
    pub fn extra_line_fragment_text_container(&self) -> Option<NsTextContainer> {
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.location(forGlyphAt:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "location(forGlyphAt:)"))]
    pub fn location(&self, glyph_index: isize) -> CgPoint {
        let _ = glyph_index;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.notShownAttribute(forGlyphAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "notShownAttribute(forGlyphAt:)")
    )]
    pub fn not_shown_attribute(&self, glyph_index: isize) -> bool {
        let _ = glyph_index;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.drawsOutsideLineFragment(forGlyphAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawsOutsideLineFragment(forGlyphAt:)")
    )]
    pub fn draws_outside_line_fragment(&self, glyph_index: isize) -> bool {
        let _ = glyph_index;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.attachmentSize(forGlyphAt:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "attachmentSize(forGlyphAt:)"))]
    pub fn attachment_size(&self, glyph_index: isize) -> CgSize {
        let _ = glyph_index;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.truncatedGlyphRange(inLineFragmentForGlyphAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "truncatedGlyphRange(inLineFragmentForGlyphAt:)")
    )]
    pub fn truncated_glyph_range(&self, glyph_index: isize) -> NsRange {
        let _ = glyph_index;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.glyphRange(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "glyphRange(for:)"))]
    pub fn glyph_range_for(&self, container: &NsTextContainer) -> NsRange {
        let _ = container;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.range(ofNominallySpacedGlyphsContaining:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "range(ofNominallySpacedGlyphsContaining:)")
    )]
    pub fn range(&self, glyph_index: isize) -> NsRange {
        let _ = glyph_index;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.boundingRect(forGlyphRange:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "boundingRect(forGlyphRange:in:)")
    )]
    pub fn bounding_rect(&self, glyph_range: NsRange, container: &NsTextContainer) -> CgRect {
        let _ = (glyph_range, container);
        match self.absent {}
    }
}
