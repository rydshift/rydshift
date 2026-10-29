// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLayoutManager {
    /// `UIKit.NSLayoutManager.glyphRange(forBoundingRect:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "glyphRange(forBoundingRect:in:)")
    )]
    pub fn glyph_range_for_bounding_rect_in(
        &self,
        bounds: CgRect,
        container: &NsTextContainer,
    ) -> NsRange {
        let _ = (bounds, container);
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.glyphRange(forBoundingRectWithoutAdditionalLayout:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "glyphRange(forBoundingRectWithoutAdditionalLayout:in:)")
    )]
    pub fn glyph_range_for_bounding_rect_without_additional_layout_in(
        &self,
        bounds: CgRect,
        container: &NsTextContainer,
    ) -> NsRange {
        let _ = (bounds, container);
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.glyphIndex(for:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "glyphIndex(for:in:)"))]
    pub fn glyph_index(&self, point: CgPoint, container: &NsTextContainer) -> isize {
        let _ = (point, container);
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.fractionOfDistanceThroughGlyph(for:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fractionOfDistanceThroughGlyph(for:in:)")
    )]
    pub fn fraction_of_distance_through_glyph(
        &self,
        point: CgPoint,
        container: &NsTextContainer,
    ) -> f64 {
        let _ = (point, container);
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.drawBackground(forGlyphRange:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawBackground(forGlyphRange:at:)")
    )]
    pub fn draw_background(&self, glyphs_to_show: NsRange, origin: CgPoint) {
        let _ = (glyphs_to_show, origin);
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.drawGlyphs(forGlyphRange:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawGlyphs(forGlyphRange:at:)")
    )]
    pub fn draw_glyphs(&self, glyphs_to_show: NsRange, origin: CgPoint) {
        let _ = (glyphs_to_show, origin);
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.drawUnderline(forGlyphRange:underlineType:baselineOffset:lineFragmentRect:lineFragmentGlyphRange:containerOrigin:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "drawUnderline(forGlyphRange:underlineType:baselineOffset:lineFragmentRect:lineFragmentGlyphRange:containerOrigin:)"
        )
    )]
    pub fn draw_underline(
        &self,
        glyph_range: NsRange,
        underline_val: NsUnderlineStyle,
        baseline_offset: f64,
        line_rect: CgRect,
        line_glyph_range: NsRange,
        container_origin: CgPoint,
    ) {
        let _ = (
            glyph_range,
            underline_val,
            baseline_offset,
            line_rect,
            line_glyph_range,
            container_origin,
        );
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.underlineGlyphRange(_:underlineType:lineFragmentRect:lineFragmentGlyphRange:containerOrigin:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "underlineGlyphRange(_:underlineType:lineFragmentRect:lineFragmentGlyphRange:containerOrigin:)"
        )
    )]
    pub fn underline_glyph_range(
        &self,
        glyph_range: NsRange,
        underline_val: NsUnderlineStyle,
        line_rect: CgRect,
        line_glyph_range: NsRange,
        container_origin: CgPoint,
    ) {
        let _ = (
            glyph_range,
            underline_val,
            line_rect,
            line_glyph_range,
            container_origin,
        );
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.drawStrikethrough(forGlyphRange:strikethroughType:baselineOffset:lineFragmentRect:lineFragmentGlyphRange:containerOrigin:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "drawStrikethrough(forGlyphRange:strikethroughType:baselineOffset:lineFragmentRect:lineFragmentGlyphRange:containerOrigin:)"
        )
    )]
    pub fn draw_strikethrough(
        &self,
        glyph_range: NsRange,
        strikethrough_val: NsUnderlineStyle,
        baseline_offset: f64,
        line_rect: CgRect,
        line_glyph_range: NsRange,
        container_origin: CgPoint,
    ) {
        let _ = (
            glyph_range,
            strikethrough_val,
            baseline_offset,
            line_rect,
            line_glyph_range,
            container_origin,
        );
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.strikethroughGlyphRange(_:strikethroughType:lineFragmentRect:lineFragmentGlyphRange:containerOrigin:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "strikethroughGlyphRange(_:strikethroughType:lineFragmentRect:lineFragmentGlyphRange:containerOrigin:)"
        )
    )]
    pub fn strikethrough_glyph_range(
        &self,
        glyph_range: NsRange,
        strikethrough_val: NsUnderlineStyle,
        line_rect: CgRect,
        line_glyph_range: NsRange,
        container_origin: CgPoint,
    ) {
        let _ = (
            glyph_range,
            strikethrough_val,
            line_rect,
            line_glyph_range,
            container_origin,
        );
        match self.absent {}
    }
}

impl NsLayoutManager {
    /// `UIKit.NSLayoutManager.glyph(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "glyph(at:)"))]
    pub fn glyph(&self, glyph_index: isize) -> u16 {
        let _ = glyph_index;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.NSLayoutManager.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.NSLayoutManager.ControlCharacterAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSLayoutManager.ControlCharacterAction", options)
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
    /// `UIKit.NSLayoutManager.ControlCharacterAction.zeroAdvancement`.
    pub const ZERO_ADVANCEMENT: NsLayoutManagerControlCharacterAction =
        NsLayoutManagerControlCharacterAction(1);

    /// `UIKit.NSLayoutManager.ControlCharacterAction.whitespace`.
    pub const WHITESPACE: NsLayoutManagerControlCharacterAction =
        NsLayoutManagerControlCharacterAction(2);

    /// `UIKit.NSLayoutManager.ControlCharacterAction.horizontalTab`.
    pub const HORIZONTAL_TAB: NsLayoutManagerControlCharacterAction =
        NsLayoutManagerControlCharacterAction(4);

    /// `UIKit.NSLayoutManager.ControlCharacterAction.lineBreak`.
    pub const LINE_BREAK: NsLayoutManagerControlCharacterAction =
        NsLayoutManagerControlCharacterAction(8);

    /// `UIKit.NSLayoutManager.ControlCharacterAction.paragraphBreak`.
    pub const PARAGRAPH_BREAK: NsLayoutManagerControlCharacterAction =
        NsLayoutManagerControlCharacterAction(16);

    /// `UIKit.NSLayoutManager.ControlCharacterAction.containerBreak`.
    pub const CONTAINER_BREAK: NsLayoutManagerControlCharacterAction =
        NsLayoutManagerControlCharacterAction(32);
}
