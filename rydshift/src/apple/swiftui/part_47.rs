// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl GraphicsContext {
    /// `SwiftUICore.GraphicsContext.draw(_:at:anchor:)`.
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

    /// `SwiftUICore.GraphicsContext.draw(_:in:style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:in:style:)"))]
    pub fn draw_in_style_image(&self, image: &Image, rect: CgRect, style: &FillStyle) {
        let _ = (image, rect, style);
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.draw(_:at:anchor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:at:anchor:)"))]
    pub fn draw_at_anchor_image(&self, image: &Image, point: CgPoint, anchor: &UnitPoint) {
        let _ = (image, point, anchor);
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.resolve(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resolve(_:)"))]
    pub fn resolve_text(&self, text: &Text) -> GraphicsContextResolvedText {
        let _ = text;
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.draw(_:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:in:)"))]
    pub fn draw_in_graphics_context_resolved_text(
        &self,
        text: &GraphicsContextResolvedText,
        rect: CgRect,
    ) {
        let _ = (text, rect);
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.draw(_:at:anchor:)`.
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

    /// `SwiftUICore.GraphicsContext.draw(_:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:in:)"))]
    pub fn draw_in_text(&self, text: &Text, rect: CgRect) {
        let _ = (text, rect);
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.draw(_:at:anchor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:at:anchor:)"))]
    pub fn draw_at_anchor_text(&self, text: &Text, point: CgPoint, anchor: &UnitPoint) {
        let _ = (text, point, anchor);
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.draw(_:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:in:)"))]
    pub fn draw_in_graphics_context_resolved_symbol(
        &self,
        symbol: &GraphicsContextResolvedSymbol,
        rect: CgRect,
    ) {
        let _ = (symbol, rect);
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.draw(_:at:anchor:)`.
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
    /// `SwiftUICore.GraphicsContext.draw(_:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:options:)"))]
    pub fn draw_options_text_layout_line(
        &self,
        line: &TextLayoutLine,
        options: &TextLayoutDrawingOptions,
    ) {
        let _ = (line, options);
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.draw(_:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:options:)"))]
    pub fn draw_options_text_layout_run(
        &self,
        run: &TextLayoutRun,
        options: &TextLayoutDrawingOptions,
    ) {
        let _ = (run, options);
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.draw(_:options:)`.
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

/// `SwiftUICore.GraphicsContext.BlendMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.GraphicsContext.BlendMode")
)]
pub struct GraphicsContextBlendMode {
    pub(crate) absent: Absent,
}

impl Clone for GraphicsContextBlendMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GraphicsContextBlendMode {
    /// `SwiftUICore.GraphicsContext.BlendMode.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> i32 {
        match self.absent {}
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: i32) -> GraphicsContextBlendMode {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.normal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "normal"))]
    pub fn normal(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.multiply`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "multiply"))]
    pub fn multiply(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.screen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "screen"))]
    pub fn screen(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.overlay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "overlay"))]
    pub fn overlay(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.darken`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "darken"))]
    pub fn darken(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.lighten`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lighten"))]
    pub fn lighten(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.colorDodge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "colorDodge"))]
    pub fn color_dodge(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }

    /// `SwiftUICore.GraphicsContext.BlendMode.colorBurn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "colorBurn"))]
    pub fn color_burn(platform: Platform) -> GraphicsContextBlendMode {
        platform.never()
    }
}
