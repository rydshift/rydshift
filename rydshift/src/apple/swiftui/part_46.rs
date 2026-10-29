// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl GraphicsContext {
    /// `SwiftUICore.GraphicsContext.opacity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "opacity"))]
    pub fn opacity(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.GraphicsContext.opacity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "opacity", set))]
    pub fn set_opacity(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.blendMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "blendMode"))]
    pub fn blend_mode(&self) -> GraphicsContextBlendMode {
        match self.absent {}
    }

    /// Sets `SwiftUICore.GraphicsContext.blendMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "blendMode", set))]
    pub fn set_blend_mode(&mut self, value: &GraphicsContextBlendMode) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.environment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "environment"))]
    pub fn environment(&self) -> EnvironmentValues {
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.transform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transform"))]
    pub fn transform(&self) -> CgAffineTransform {
        match self.absent {}
    }

    /// Sets `SwiftUICore.GraphicsContext.transform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transform", set))]
    pub fn set_transform(&mut self, value: CgAffineTransform) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.scaleBy(x:y:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scaleBy(x:y:)"))]
    pub fn scale_by(&mut self, x: f64, y: f64) {
        let _ = (x, y);
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.translateBy(x:y:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "translateBy(x:y:)"))]
    pub fn translate_by(&mut self, x: f64, y: f64) {
        let _ = (x, y);
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.rotate(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rotate(by:)"))]
    pub fn rotate(&mut self, angle: &Angle) {
        let _ = angle;
        match self.absent {}
    }
}

impl GraphicsContext {
    /// `SwiftUICore.GraphicsContext.concatenate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "concatenate(_:)"))]
    pub fn concatenate(&mut self, matrix: CgAffineTransform) {
        let _ = matrix;
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.clipBoundingRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clipBoundingRect"))]
    pub fn clip_bounding_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.clip(to:style:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "clip(to:style:options:)"))]
    pub fn clip(&mut self, path: &Path, style: &FillStyle, options: &GraphicsContextClipOptions) {
        let _ = (path, style, options);
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.addFilter(_:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addFilter(_:options:)"))]
    pub fn add_filter(
        &mut self,
        filter: &GraphicsContextFilter,
        options: &GraphicsContextFilterOptions,
    ) {
        let _ = (filter, options);
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.resolve(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resolve(_:)"))]
    pub fn resolve_graphics_context_shading(
        &self,
        shading: &GraphicsContextShading,
    ) -> GraphicsContextShading {
        let _ = shading;
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.fill(_:with:style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fill(_:with:style:)"))]
    pub fn fill(&self, path: &Path, shading: &GraphicsContextShading, style: &FillStyle) {
        let _ = (path, shading, style);
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.stroke(_:with:style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stroke(_:with:style:)"))]
    pub fn stroke_with_style(
        &self,
        path: &Path,
        shading: &GraphicsContextShading,
        style: &StrokeStyle,
    ) {
        let _ = (path, shading, style);
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.stroke(_:with:lineWidth:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stroke(_:with:lineWidth:)"))]
    pub fn stroke_with_line_width(
        &self,
        path: &Path,
        shading: &GraphicsContextShading,
        line_width: f64,
    ) {
        let _ = (path, shading, line_width);
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.resolve(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resolve(_:)"))]
    pub fn resolve_image(&self, image: &Image) -> GraphicsContextResolvedImage {
        let _ = image;
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.draw(_:in:style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:in:style:)"))]
    pub fn draw_in_style_graphics_context_resolved_image(
        &self,
        image: &GraphicsContextResolvedImage,
        rect: CgRect,
        style: &FillStyle,
    ) {
        let _ = (image, rect, style);
        match self.absent {}
    }
}
