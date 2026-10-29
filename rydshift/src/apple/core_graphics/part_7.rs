// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CgContext {
    /// `CoreGraphics.CGContext.clip(to:mask:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "clip(to:mask:)"))]
    pub fn clip_to_mask(&self, rect: CgRect, mask: &CgImage) {
        let _ = (rect, mask);
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.boundingBoxOfClipPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "boundingBoxOfClipPath"))]
    pub fn bounding_box_of_clip_path(&self) -> CgRect {
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setFillColor(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setFillColor(_:)"))]
    pub fn set_fill_color(&self, color: &CgColor) {
        let _ = color;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setStrokeColor(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setStrokeColor(_:)"))]
    pub fn set_stroke_color(&self, color: &CgColor) {
        let _ = color;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setFillColorSpace(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setFillColorSpace(_:)"))]
    pub fn set_fill_color_space(&self, space: &CgColorSpace) {
        let _ = space;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setStrokeColorSpace(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setStrokeColorSpace(_:)"))]
    pub fn set_stroke_color_space(&self, space: &CgColorSpace) {
        let _ = space;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setPatternPhase(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setPatternPhase(_:)"))]
    pub fn set_pattern_phase(&self, phase: CgSize) {
        let _ = phase;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setFillColor(gray:alpha:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setFillColor(gray:alpha:)"))]
    pub fn set_fill_color_gray_alpha(&self, gray: f64, alpha: f64) {
        let _ = (gray, alpha);
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setStrokeColor(gray:alpha:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setStrokeColor(gray:alpha:)"))]
    pub fn set_stroke_color_gray_alpha(&self, gray: f64, alpha: f64) {
        let _ = (gray, alpha);
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setFillColor(red:green:blue:alpha:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setFillColor(red:green:blue:alpha:)")
    )]
    pub fn set_fill_color_red_green_blue_alpha(&self, red: f64, green: f64, blue: f64, alpha: f64) {
        let _ = (red, green, blue, alpha);
        match self.absent {}
    }
}

impl CgContext {
    /// `CoreGraphics.CGContext.setStrokeColor(red:green:blue:alpha:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setStrokeColor(red:green:blue:alpha:)")
    )]
    pub fn set_stroke_color_red_green_blue_alpha(
        &self,
        red: f64,
        green: f64,
        blue: f64,
        alpha: f64,
    ) {
        let _ = (red, green, blue, alpha);
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setFillColor(cyan:magenta:yellow:black:alpha:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setFillColor(cyan:magenta:yellow:black:alpha:)")
    )]
    pub fn set_fill_color_cyan_magenta_yellow_black_alpha(
        &self,
        cyan: f64,
        magenta: f64,
        yellow: f64,
        black: f64,
        alpha: f64,
    ) {
        let _ = (cyan, magenta, yellow, black, alpha);
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setStrokeColor(cyan:magenta:yellow:black:alpha:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setStrokeColor(cyan:magenta:yellow:black:alpha:)")
    )]
    pub fn set_stroke_color_cyan_magenta_yellow_black_alpha(
        &self,
        cyan: f64,
        magenta: f64,
        yellow: f64,
        black: f64,
        alpha: f64,
    ) {
        let _ = (cyan, magenta, yellow, black, alpha);
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setRenderingIntent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setRenderingIntent(_:)"))]
    pub fn set_rendering_intent(&self, intent: CgColorRenderingIntent) {
        let _ = intent;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setEDRTargetHeadroom(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setEDRTargetHeadroom(_:)"))]
    pub fn set_edr_target_headroom(&self, headroom: f32) -> bool {
        let _ = headroom;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.interpolationQuality`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interpolationQuality"))]
    pub fn interpolation_quality(&self) -> CgInterpolationQuality {
        match self.absent {}
    }

    /// Sets `CoreGraphics.CGContext.interpolationQuality`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interpolationQuality", set))]
    pub fn set_interpolation_quality(&self, value: CgInterpolationQuality) {
        let _ = value;
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setShadow(offset:blur:color:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setShadow(offset:blur:color:)")
    )]
    pub fn set_shadow_offset_blur_color(&self, offset: CgSize, blur: f64, color: Option<&CgColor>) {
        let _ = (offset, blur, color);
        match self.absent {}
    }

    /// `CoreGraphics.CGContext.setShadow(offset:blur:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setShadow(offset:blur:)"))]
    pub fn set_shadow_offset_blur(&self, offset: CgSize, blur: f64) {
        let _ = (offset, blur);
        match self.absent {}
    }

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
}
