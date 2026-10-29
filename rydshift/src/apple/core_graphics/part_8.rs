// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CgContext {
    /// `CoreGraphics.CGContext.drawLinearGradient(_:start:end:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawLinearGradient(_:start:end:options:)")
    )]
    pub fn draw_linear_gradient(
        &self,
        gradient: &CgGradient,
        start_point: CgPoint,
        end_point: CgPoint,
        options: CgGradientDrawingOptions,
    ) {
        let _ = (gradient, start_point, end_point, options);
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.drawRadialGradient(_:startCenter:startRadius:endCenter:endRadius:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "drawRadialGradient(_:startCenter:startRadius:endCenter:endRadius:options:)"
        )
    )]
    pub fn draw_radial_gradient(
        &self,
        gradient: &CgGradient,
        start_center: CgPoint,
        start_radius: f64,
        end_center: CgPoint,
        end_radius: f64,
        options: CgGradientDrawingOptions,
    ) {
        let _ = (
            gradient,
            start_center,
            start_radius,
            end_center,
            end_radius,
            options,
        );
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.drawShading(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawShading(_:)"))]
    pub fn draw_shading(&self, shading: &CgShading) {
        let _ = shading;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setCharacterSpacing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setCharacterSpacing(_:)"))]
    pub fn set_character_spacing(&self, spacing: f64) {
        let _ = spacing;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.textMatrix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textMatrix"))]
    pub fn text_matrix(&self) -> CgAffineTransform {
        match self.absent {}
    }

    /// Sets `CoreGraphics.CGContext.textMatrix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textMatrix", set))]
    pub fn set_text_matrix(&self, value: CgAffineTransform) {
        let _ = value;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setTextDrawingMode(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setTextDrawingMode(_:)"))]
    pub fn set_text_drawing_mode(&self, mode: CgTextDrawingMode) {
        let _ = mode;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setFont(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setFont(_:)"))]
    pub fn set_font(&self, font: &CgFont) {
        let _ = font;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setFontSize(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setFontSize(_:)"))]
    pub fn set_font_size(&self, size: f64) {
        let _ = size;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.drawPDFPage(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawPDFPage(_:)"))]
    pub fn draw_pdf_page(&self, page: &CgpdfPage) {
        let _ = page;
        match self.absent {}
    }
}

impl CgContext {
    /// `CoreGraphics.CGContext.endPage()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endPage()"))]
    pub fn end_page(&self) {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.flush()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "flush()"))]
    pub fn flush(&self) {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.synchronize()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "synchronize()"))]
    pub fn synchronize(&self) {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.synchronizeAttributes()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "synchronizeAttributes()",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn synchronize_attributes(&self, since: Since26_0) {
        let _ = since;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setShouldAntialias(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setShouldAntialias(_:)"))]
    pub fn set_should_antialias(&self, should_antialias: bool) {
        let _ = should_antialias;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setAllowsAntialiasing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAllowsAntialiasing(_:)"))]
    pub fn set_allows_antialiasing(&self, allows_antialiasing: bool) {
        let _ = allows_antialiasing;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setShouldSmoothFonts(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setShouldSmoothFonts(_:)"))]
    pub fn set_should_smooth_fonts(&self, should_smooth_fonts: bool) {
        let _ = should_smooth_fonts;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setAllowsFontSmoothing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAllowsFontSmoothing(_:)"))]
    pub fn set_allows_font_smoothing(&self, allows_font_smoothing: bool) {
        let _ = allows_font_smoothing;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setShouldSubpixelPositionFonts(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setShouldSubpixelPositionFonts(_:)")
    )]
    pub fn set_should_subpixel_position_fonts(&self, should_subpixel_position_fonts: bool) {
        let _ = should_subpixel_position_fonts;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setAllowsFontSubpixelPositioning(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAllowsFontSubpixelPositioning(_:)")
    )]
    pub fn set_allows_font_subpixel_positioning(&self, allows_font_subpixel_positioning: bool) {
        let _ = allows_font_subpixel_positioning;
        match self.absent {}
    }
}
