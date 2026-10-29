// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSATSTypesetter`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSATSTypesetter"))]
pub struct NsatsTypesetter {
    pub(crate) absent: Absent,
}

impl Clone for NsatsTypesetter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsatsTypesetter {
    /// The value as a `AppKit.NSTypesetter`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_typesetter(&self) -> NsTypesetter {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSATSTypesetter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsatsTypesetter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsatsTypesetter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsatsTypesetter {
    /// `AppKit.NSATSTypesetter.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(platform: Platform) -> NsatsTypesetter {
        platform.never()
    }

    /// `AppKit.NSATSTypesetter.usesFontLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFontLeading"))]
    pub fn uses_font_leading(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSATSTypesetter.usesFontLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFontLeading", set))]
    pub fn set_uses_font_leading(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSATSTypesetter.typesetterBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "typesetterBehavior"))]
    pub fn typesetter_behavior(&self) -> NsLayoutManagerTypesetterBehavior {
        match self.absent {}
    }

    /// Sets `AppKit.NSATSTypesetter.typesetterBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "typesetterBehavior", set))]
    pub fn set_typesetter_behavior(&self, value: NsLayoutManagerTypesetterBehavior) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSATSTypesetter.hyphenationFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hyphenationFactor"))]
    pub fn hyphenation_factor(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `AppKit.NSATSTypesetter.hyphenationFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hyphenationFactor", set))]
    pub fn set_hyphenation_factor(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSATSTypesetter.lineFragmentPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineFragmentPadding"))]
    pub fn line_fragment_padding(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSATSTypesetter.lineFragmentPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineFragmentPadding", set))]
    pub fn set_line_fragment_padding(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSATSTypesetter.substituteFont(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "substituteFont(for:)"))]
    pub fn substitute_font(&self, original_font: &NsFont) -> NsFont {
        let _ = original_font;
        match self.absent {}
    }
}

impl NsatsTypesetter {
    /// `AppKit.NSATSTypesetter.textTab(forGlyphLocation:writingDirection:maxLocation:)`.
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

    /// `AppKit.NSATSTypesetter.bidiProcessingEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bidiProcessingEnabled"))]
    pub fn bidi_processing_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSATSTypesetter.bidiProcessingEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "bidiProcessingEnabled", set)
    )]
    pub fn set_bidi_processing_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSATSTypesetter.attributedString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedString"))]
    pub fn attributed_string(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `AppKit.NSATSTypesetter.attributedString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedString", set))]
    pub fn set_attributed_string(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSATSTypesetter.setParagraphGlyphRange(_:separatorGlyphRange:)`.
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

    /// `AppKit.NSATSTypesetter.paragraphGlyphRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paragraphGlyphRange"))]
    pub fn paragraph_glyph_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSATSTypesetter.paragraphSeparatorGlyphRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "paragraphSeparatorGlyphRange")
    )]
    pub fn paragraph_separator_glyph_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSATSTypesetter.lineSpacing(afterGlyphAt:withProposedLineFragmentRect:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "lineSpacing(afterGlyphAt:withProposedLineFragmentRect:)")
    )]
    pub fn line_spacing(&self, glyph_index: isize, rect: CgRect) -> f64 {
        let _ = (glyph_index, rect);
        match self.absent {}
    }

    /// `AppKit.NSATSTypesetter.paragraphSpacing(beforeGlyphAt:withProposedLineFragmentRect:)`.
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
}
