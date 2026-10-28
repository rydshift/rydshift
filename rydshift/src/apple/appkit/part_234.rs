// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLayoutManager {
    /// `AppKit.NSLayoutManager.showAttachmentCell(_:in:characterIndex:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "showAttachmentCell(_:in:characterIndex:)")
    )]
    pub fn show_attachment_cell(&self, cell: &NsCell, rect: CgRect, attachment_index: isize) {
        let _ = (cell, rect, attachment_index);
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.setLayoutRect(_:for:glyphRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setLayoutRect(_:for:glyphRange:)")
    )]
    pub fn set_layout_rect(&self, rect: CgRect, block: &NsTextBlock, glyph_range: NsRange) {
        let _ = (rect, block, glyph_range);
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.setBoundsRect(_:for:glyphRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setBoundsRect(_:for:glyphRange:)")
    )]
    pub fn set_bounds_rect(&self, rect: CgRect, block: &NsTextBlock, glyph_range: NsRange) {
        let _ = (rect, block, glyph_range);
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.layoutRect(for:glyphRange:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "layoutRect(for:glyphRange:)"))]
    pub fn layout_rect(&self, block: &NsTextBlock, glyph_range: NsRange) -> CgRect {
        let _ = (block, glyph_range);
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.boundsRect(for:glyphRange:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "boundsRect(for:glyphRange:)"))]
    pub fn bounds_rect(&self, block: &NsTextBlock, glyph_range: NsRange) -> CgRect {
        let _ = (block, glyph_range);
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.removeTemporaryAttribute(_:forCharacterRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeTemporaryAttribute(_:forCharacterRange:)")
    )]
    pub fn remove_temporary_attribute(
        &self,
        attr_name: &NsAttributedStringKey,
        char_range: NsRange,
    ) {
        let _ = (attr_name, char_range);
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.addTemporaryAttribute(_:value:forCharacterRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addTemporaryAttribute(_:value:forCharacterRange:)")
    )]
    pub fn add_temporary_attribute(
        &self,
        attr_name: &NsAttributedStringKey,
        value: &NsObject,
        char_range: NsRange,
    ) {
        let _ = (attr_name, value, char_range);
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.defaultLineHeight(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "defaultLineHeight(for:)"))]
    pub fn default_line_height(&self, the_font: &NsFont) -> f64 {
        let _ = the_font;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.defaultBaselineOffset(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "defaultBaselineOffset(for:)"))]
    pub fn default_baseline_offset(&self, the_font: &NsFont) -> f64 {
        let _ = the_font;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.rulerMarkers(for:paragraphStyle:ruler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rulerMarkers(for:paragraphStyle:ruler:)")
    )]
    pub fn ruler_markers(
        &self,
        view: &NsTextView,
        style: &NsParagraphStyle,
        ruler: &NsRulerView,
    ) -> Vec<NsRulerMarker> {
        let _ = (view, style, ruler);
        match self.absent {}
    }
}

impl NsLayoutManager {
    /// `AppKit.NSLayoutManager.rulerAccessoryView(for:paragraphStyle:ruler:enabled:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rulerAccessoryView(for:paragraphStyle:ruler:enabled:)")
    )]
    pub fn ruler_accessory_view(
        &self,
        view: &NsTextView,
        style: &NsParagraphStyle,
        ruler: &NsRulerView,
        is_enabled: bool,
    ) -> Option<NsView> {
        let _ = (view, style, ruler, is_enabled);
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.layoutManagerOwnsFirstResponder(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "layoutManagerOwnsFirstResponder(in:)")
    )]
    pub fn layout_manager_owns_first_responder(&self, window: &NsWindow) -> bool {
        let _ = window;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.firstTextView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstTextView"))]
    pub fn first_text_view(&self) -> Option<NsTextView> {
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.textViewForBeginningOfSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textViewForBeginningOfSelection")
    )]
    pub fn text_view_for_beginning_of_selection(&self) -> Option<NsTextView> {
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.glyphGenerator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "glyphGenerator"))]
    pub fn glyph_generator(&self) -> NsGlyphGenerator {
        match self.absent {}
    }

    /// Sets `AppKit.NSLayoutManager.glyphGenerator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "glyphGenerator", set))]
    pub fn set_glyph_generator(&self, value: &NsGlyphGenerator) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.attributedString()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "attributedString()"))]
    pub fn attributed_string(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.layoutOptions()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "layoutOptions()"))]
    pub fn layout_options(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSLayoutManager.ControlCharacterAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSLayoutManager.ControlCharacterAction", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLayoutManagerControlCharacterAction(pub isize);

impl std::ops::BitOr for NsLayoutManagerControlCharacterAction {
    type Output = NsLayoutManagerControlCharacterAction;

    fn bitor(
        self,
        other: NsLayoutManagerControlCharacterAction,
    ) -> NsLayoutManagerControlCharacterAction {
        NsLayoutManagerControlCharacterAction(self.0 | other.0)
    }
}

impl NsLayoutManagerControlCharacterAction {
    /// `AppKit.NSLayoutManager.ControlCharacterAction.zeroAdvancement`.
    pub const ZERO_ADVANCEMENT: NsLayoutManagerControlCharacterAction =
        NsLayoutManagerControlCharacterAction(1);

    /// `AppKit.NSLayoutManager.ControlCharacterAction.whitespace`.
    pub const WHITESPACE: NsLayoutManagerControlCharacterAction =
        NsLayoutManagerControlCharacterAction(2);

    /// `AppKit.NSLayoutManager.ControlCharacterAction.horizontalTab`.
    pub const HORIZONTAL_TAB: NsLayoutManagerControlCharacterAction =
        NsLayoutManagerControlCharacterAction(4);

    /// `AppKit.NSLayoutManager.ControlCharacterAction.lineBreak`.
    pub const LINE_BREAK: NsLayoutManagerControlCharacterAction =
        NsLayoutManagerControlCharacterAction(8);

    /// `AppKit.NSLayoutManager.ControlCharacterAction.paragraphBreak`.
    pub const PARAGRAPH_BREAK: NsLayoutManagerControlCharacterAction =
        NsLayoutManagerControlCharacterAction(16);

    /// `AppKit.NSLayoutManager.ControlCharacterAction.containerBreak`.
    pub const CONTAINER_BREAK: NsLayoutManagerControlCharacterAction =
        NsLayoutManagerControlCharacterAction(32);
}
