// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl GraphicsContext {
    /// `SwiftUI.GraphicsContext.concatenate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "concatenate(_:)"))]
    pub fn concatenate(&mut self, matrix: CgAffineTransform) {
        let _ = matrix;
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.clipBoundingRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clipBoundingRect"))]
    pub fn clip_bounding_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.clip(to:style:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "clip(to:style:options:)"))]
    pub fn clip(&mut self, path: &Path, style: &FillStyle, options: &GraphicsContextClipOptions) {
        let _ = (path, style, options);
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.addFilter(_:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addFilter(_:options:)"))]
    pub fn add_filter(
        &mut self,
        filter: &GraphicsContextFilter,
        options: &GraphicsContextFilterOptions,
    ) {
        let _ = (filter, options);
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.resolve(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resolve(_:)"))]
    pub fn resolve_graphics_context_shading(
        &self,
        shading: &GraphicsContextShading,
    ) -> GraphicsContextShading {
        let _ = shading;
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.fill(_:with:style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fill(_:with:style:)"))]
    pub fn fill(&self, path: &Path, shading: &GraphicsContextShading, style: &FillStyle) {
        let _ = (path, shading, style);
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.stroke(_:with:style:)`.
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

    /// `SwiftUI.GraphicsContext.stroke(_:with:lineWidth:)`.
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

    /// `SwiftUI.GraphicsContext.resolve(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resolve(_:)"))]
    pub fn resolve_image(&self, image: &Image) -> GraphicsContextResolvedImage {
        let _ = image;
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.draw(_:in:style:)`.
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

impl GraphicsContext {
    /// `SwiftUI.GraphicsContext.draw(_:at:anchor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:at:anchor:)"))]
    pub fn draw_at_anchor_graphics_context_resolved_image(
        &self,
        image: &GraphicsContextResolvedImage,
        point: CgPoint,
        anchor: &UnitPoint,
    ) {
        let _ = (image, point, anchor);
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.draw(_:in:style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:in:style:)"))]
    pub fn draw_in_style_image(&self, image: &Image, rect: CgRect, style: &FillStyle) {
        let _ = (image, rect, style);
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.draw(_:at:anchor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:at:anchor:)"))]
    pub fn draw_at_anchor_image(&self, image: &Image, point: CgPoint, anchor: &UnitPoint) {
        let _ = (image, point, anchor);
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.resolve(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resolve(_:)"))]
    pub fn resolve_text(&self, text: &Text) -> GraphicsContextResolvedText {
        let _ = text;
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.draw(_:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:in:)"))]
    pub fn draw_in_graphics_context_resolved_text(
        &self,
        text: &GraphicsContextResolvedText,
        rect: CgRect,
    ) {
        let _ = (text, rect);
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.draw(_:at:anchor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:at:anchor:)"))]
    pub fn draw_at_anchor_graphics_context_resolved_text(
        &self,
        text: &GraphicsContextResolvedText,
        point: CgPoint,
        anchor: &UnitPoint,
    ) {
        let _ = (text, point, anchor);
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.draw(_:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:in:)"))]
    pub fn draw_in_text(&self, text: &Text, rect: CgRect) {
        let _ = (text, rect);
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.draw(_:at:anchor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:at:anchor:)"))]
    pub fn draw_at_anchor_text(&self, text: &Text, point: CgPoint, anchor: &UnitPoint) {
        let _ = (text, point, anchor);
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.draw(_:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:in:)"))]
    pub fn draw_in_graphics_context_resolved_symbol(
        &self,
        symbol: &GraphicsContextResolvedSymbol,
        rect: CgRect,
    ) {
        let _ = (symbol, rect);
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.draw(_:at:anchor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:at:anchor:)"))]
    pub fn draw_at_anchor_graphics_context_resolved_symbol(
        &self,
        symbol: &GraphicsContextResolvedSymbol,
        point: CgPoint,
        anchor: &UnitPoint,
    ) {
        let _ = (symbol, point, anchor);
        match self.absent {}
    }
}

impl GraphicsContext {
    /// `SwiftUI.GraphicsContext.draw(_:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:options:)"))]
    pub fn draw_options_text_layout_line(
        &self,
        line: &TextLayoutLine,
        options: &TextLayoutDrawingOptions,
    ) {
        let _ = (line, options);
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.draw(_:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:options:)"))]
    pub fn draw_options_text_layout_run(
        &self,
        run: &TextLayoutRun,
        options: &TextLayoutDrawingOptions,
    ) {
        let _ = (run, options);
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.draw(_:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:options:)"))]
    pub fn draw_options_text_layout_run_slice(
        &self,
        slice: &TextLayoutRunSlice,
        options: &TextLayoutDrawingOptions,
    ) {
        let _ = (slice, options);
        match self.absent {}
    }
}
