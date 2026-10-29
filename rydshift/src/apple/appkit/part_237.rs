// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLayoutManager {
    /// `AppKit.NSLayoutManager.glyphRange(forBoundingRect:in:)`.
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

    /// `AppKit.NSLayoutManager.glyphRange(forBoundingRectWithoutAdditionalLayout:in:)`.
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

    /// `AppKit.NSLayoutManager.glyphIndex(for:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "glyphIndex(for:in:)"))]
    pub fn glyph_index(&self, point: CgPoint, container: &NsTextContainer) -> isize {
        let _ = (point, container);
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.fractionOfDistanceThroughGlyph(for:in:)`.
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

    /// `AppKit.NSLayoutManager.drawBackground(forGlyphRange:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawBackground(forGlyphRange:at:)")
    )]
    pub fn draw_background(&self, glyphs_to_show: NsRange, origin: CgPoint) {
        let _ = (glyphs_to_show, origin);
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.drawGlyphs(forGlyphRange:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawGlyphs(forGlyphRange:at:)")
    )]
    pub fn draw_glyphs(&self, glyphs_to_show: NsRange, origin: CgPoint) {
        let _ = (glyphs_to_show, origin);
        match self.absent {}
    }

    /// `AppKit.NSLayoutManager.drawUnderline(forGlyphRange:underlineType:baselineOffset:lineFragmentRect:lineFragmentGlyphRange:containerOrigin:)`.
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

    /// `AppKit.NSLayoutManager.underlineGlyphRange(_:underlineType:lineFragmentRect:lineFragmentGlyphRange:containerOrigin:)`.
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

    /// `AppKit.NSLayoutManager.drawStrikethrough(forGlyphRange:strikethroughType:baselineOffset:lineFragmentRect:lineFragmentGlyphRange:containerOrigin:)`.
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

    /// `AppKit.NSLayoutManager.strikethroughGlyphRange(_:strikethroughType:lineFragmentRect:lineFragmentGlyphRange:containerOrigin:)`.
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
