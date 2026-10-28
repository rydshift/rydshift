// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLayoutManager {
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
}

impl NsLayoutManager {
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
    rydshift_tool::apple(structure = "AppKit.NSLayoutManager.ControlCharacterAction")
)]
pub struct NsLayoutManagerControlCharacterAction {
    pub(crate) absent: Absent,
}

impl Clone for NsLayoutManagerControlCharacterAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsLayoutManagerControlCharacterAction {
    /// `AppKit.NSLayoutManager.ControlCharacterAction.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: isize,
    ) -> NsLayoutManagerControlCharacterAction {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSLayoutManager.ControlCharacterAction.zeroAdvancement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zeroAdvancement"))]
    pub fn zero_advancement(platform: Platform) -> NsLayoutManagerControlCharacterAction {
        platform.never()
    }

    /// `AppKit.NSLayoutManager.ControlCharacterAction.whitespace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "whitespace"))]
    pub fn whitespace(platform: Platform) -> NsLayoutManagerControlCharacterAction {
        platform.never()
    }

    /// `AppKit.NSLayoutManager.ControlCharacterAction.horizontalTab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "horizontalTab"))]
    pub fn horizontal_tab(platform: Platform) -> NsLayoutManagerControlCharacterAction {
        platform.never()
    }

    /// `AppKit.NSLayoutManager.ControlCharacterAction.lineBreak`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lineBreak"))]
    pub fn line_break(platform: Platform) -> NsLayoutManagerControlCharacterAction {
        platform.never()
    }

    /// `AppKit.NSLayoutManager.ControlCharacterAction.paragraphBreak`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "paragraphBreak"))]
    pub fn paragraph_break(platform: Platform) -> NsLayoutManagerControlCharacterAction {
        platform.never()
    }

    /// `AppKit.NSLayoutManager.ControlCharacterAction.containerBreak`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "containerBreak"))]
    pub fn container_break(platform: Platform) -> NsLayoutManagerControlCharacterAction {
        platform.never()
    }
}
