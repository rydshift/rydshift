// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsTypesetter {
    /// `AppKit.NSTypesetter.setNotShownAttribute(_:forGlyphRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNotShownAttribute(_:forGlyphRange:)")
    )]
    pub fn set_not_shown_attribute(&self, flag: bool, glyph_range: NsRange) {
        let _ = (flag, glyph_range);
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.setDrawsOutsideLineFragment(_:forGlyphRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setDrawsOutsideLineFragment(_:forGlyphRange:)")
    )]
    pub fn set_draws_outside_line_fragment(&self, flag: bool, glyph_range: NsRange) {
        let _ = (flag, glyph_range);
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.setAttachmentSize(_:forGlyphRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAttachmentSize(_:forGlyphRange:)")
    )]
    pub fn set_attachment_size(&self, attachment_size: CgSize, glyph_range: NsRange) {
        let _ = (attachment_size, glyph_range);
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.actionForControlCharacter(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "actionForControlCharacter(at:)")
    )]
    pub fn action_for_control_character(
        &self,
        char_index: isize,
    ) -> NsTypesetterControlCharacterAction {
        let _ = char_index;
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTypesetter {
        platform.never()
    }
}

/// `AppKit.NSTypesetterControlCharacterAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTypesetterControlCharacterAction", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTypesetterControlCharacterAction(pub usize);

impl std::ops::BitOr for NsTypesetterControlCharacterAction {
    type Output = NsTypesetterControlCharacterAction;

    fn bitor(
        self,
        other: NsTypesetterControlCharacterAction,
    ) -> NsTypesetterControlCharacterAction {
        NsTypesetterControlCharacterAction(self.0 | other.0)
    }
}

impl NsTypesetterControlCharacterAction {
    /// `AppKit.NSTypesetterControlCharacterAction.zeroAdvancementAction`.
    pub const ZERO_ADVANCEMENT_ACTION: NsTypesetterControlCharacterAction =
        NsTypesetterControlCharacterAction(1);

    /// `AppKit.NSTypesetterControlCharacterAction.whitespaceAction`.
    pub const WHITESPACE_ACTION: NsTypesetterControlCharacterAction =
        NsTypesetterControlCharacterAction(2);

    /// `AppKit.NSTypesetterControlCharacterAction.horizontalTabAction`.
    pub const HORIZONTAL_TAB_ACTION: NsTypesetterControlCharacterAction =
        NsTypesetterControlCharacterAction(4);

    /// `AppKit.NSTypesetterControlCharacterAction.lineBreakAction`.
    pub const LINE_BREAK_ACTION: NsTypesetterControlCharacterAction =
        NsTypesetterControlCharacterAction(8);

    /// `AppKit.NSTypesetterControlCharacterAction.paragraphBreakAction`.
    pub const PARAGRAPH_BREAK_ACTION: NsTypesetterControlCharacterAction =
        NsTypesetterControlCharacterAction(16);

    /// `AppKit.NSTypesetterControlCharacterAction.containerBreakAction`.
    pub const CONTAINER_BREAK_ACTION: NsTypesetterControlCharacterAction =
        NsTypesetterControlCharacterAction(32);
}

/// `AppKit.NSUnderlineStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSUnderlineStyle", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsUnderlineStyle(pub isize);

impl std::ops::BitOr for NsUnderlineStyle {
    type Output = NsUnderlineStyle;

    fn bitor(self, other: NsUnderlineStyle) -> NsUnderlineStyle {
        NsUnderlineStyle(self.0 | other.0)
    }
}
