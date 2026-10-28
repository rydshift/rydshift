// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLayoutManager {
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
        underline_val: &NsUnderlineStyle,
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
        underline_val: &NsUnderlineStyle,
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
        strikethrough_val: &NsUnderlineStyle,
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
        strikethrough_val: &NsUnderlineStyle,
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
}

impl NsLayoutManager {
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
    rydshift_tool::apple(structure = "UIKit.NSLayoutManager.ControlCharacterAction")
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
    /// `UIKit.NSLayoutManager.ControlCharacterAction.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: isize,
    ) -> NsLayoutManagerControlCharacterAction {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.NSLayoutManager.ControlCharacterAction.zeroAdvancement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zeroAdvancement"))]
    pub fn zero_advancement(platform: Platform) -> NsLayoutManagerControlCharacterAction {
        platform.never()
    }

    /// `UIKit.NSLayoutManager.ControlCharacterAction.whitespace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "whitespace"))]
    pub fn whitespace(platform: Platform) -> NsLayoutManagerControlCharacterAction {
        platform.never()
    }

    /// `UIKit.NSLayoutManager.ControlCharacterAction.horizontalTab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "horizontalTab"))]
    pub fn horizontal_tab(platform: Platform) -> NsLayoutManagerControlCharacterAction {
        platform.never()
    }

    /// `UIKit.NSLayoutManager.ControlCharacterAction.lineBreak`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lineBreak"))]
    pub fn line_break(platform: Platform) -> NsLayoutManagerControlCharacterAction {
        platform.never()
    }

    /// `UIKit.NSLayoutManager.ControlCharacterAction.paragraphBreak`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "paragraphBreak"))]
    pub fn paragraph_break(platform: Platform) -> NsLayoutManagerControlCharacterAction {
        platform.never()
    }

    /// `UIKit.NSLayoutManager.ControlCharacterAction.containerBreak`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "containerBreak"))]
    pub fn container_break(platform: Platform) -> NsLayoutManagerControlCharacterAction {
        platform.never()
    }
}

/// `UIKit.NSLayoutManager.GlyphProperty`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.NSLayoutManager.GlyphProperty")
)]
pub struct NsLayoutManagerGlyphProperty {
    pub(crate) absent: Absent,
}

impl Clone for NsLayoutManagerGlyphProperty {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
