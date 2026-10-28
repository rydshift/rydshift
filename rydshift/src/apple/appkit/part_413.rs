// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsatsTypesetter {
    /// `AppKit.NSATSTypesetter.paragraphSpacing(afterGlyphAt:withProposedLineFragmentRect:)`.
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

    /// `AppKit.NSATSTypesetter.layoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutManager"))]
    pub fn layout_manager(&self) -> Option<NsLayoutManager> {
        match self.absent {}
    }

    /// `AppKit.NSATSTypesetter.currentTextContainer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentTextContainer"))]
    pub fn current_text_container(&self) -> Option<NsTextContainer> {
        match self.absent {}
    }

    /// `AppKit.NSATSTypesetter.setHardInvalidation(_:forGlyphRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setHardInvalidation(_:forGlyphRange:)")
    )]
    pub fn set_hard_invalidation(&self, flag: bool, glyph_range: NsRange) {
        let _ = (flag, glyph_range);
        match self.absent {}
    }

    /// `AppKit.NSATSTypesetter.shouldBreakLine(byWordBeforeCharacterAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "shouldBreakLine(byWordBeforeCharacterAt:)")
    )]
    pub fn should_break_line_by_word_before_character_at(&self, char_index: isize) -> bool {
        let _ = char_index;
        match self.absent {}
    }

    /// `AppKit.NSATSTypesetter.shouldBreakLine(byHyphenatingBeforeCharacterAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "shouldBreakLine(byHyphenatingBeforeCharacterAt:)")
    )]
    pub fn should_break_line_by_hyphenating_before_character_at(&self, char_index: isize) -> bool {
        let _ = char_index;
        match self.absent {}
    }

    /// `AppKit.NSATSTypesetter.hyphenationFactor(forGlyphAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "hyphenationFactor(forGlyphAt:)")
    )]
    pub fn hyphenation_factor_for_glyph_at(&self, glyph_index: isize) -> f32 {
        let _ = glyph_index;
        match self.absent {}
    }

    /// `AppKit.NSATSTypesetter.boundingBox(forControlGlyphAt:for:proposedLineFragment:glyphPosition:characterIndex:)`.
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

    /// `AppKit.NSATSTypesetter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsatsTypesetter {
        platform.never()
    }
}

/// `AppKit.NSCIImageRep`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSCIImageRep"))]
pub struct NsciImageRep {
    pub(crate) absent: Absent,
}

impl Clone for NsciImageRep {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsciImageRep {
    /// The value as a `AppKit.NSImageRep`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_image_rep(&self) -> NsImageRep {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCIImageRep`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsciImageRep> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsciImageRep) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsciImageRep {
    /// `AppKit.NSCIImageRep.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsciImageRep {
        platform.never()
    }

    /// `AppKit.NSCIImageRep.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsciImageRep> {
        let _ = coder;
        platform.never()
    }
}

/// `AppKit.NSPDFImageRep`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSPDFImageRep"))]
pub struct NspdfImageRep {
    pub(crate) absent: Absent,
}

impl Clone for NspdfImageRep {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NspdfImageRep {
    /// The value as a `AppKit.NSImageRep`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_image_rep(&self) -> NsImageRep {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPDFImageRep`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NspdfImageRep> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NspdfImageRep) -> bool {
        let _ = other;
        match self.absent {}
    }
}
