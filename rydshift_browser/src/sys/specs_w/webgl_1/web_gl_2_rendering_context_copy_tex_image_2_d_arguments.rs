// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The arguments of `WebGl2RenderingContext::copy_tex_image_2_d`, each by its name.
#[cfg_attr(rydshift, rydshift::host(arguments))]
pub struct WebGl2RenderingContextCopyTexImage2DArguments {
    pub target: u32,
    pub level: i32,
    pub internalformat: u32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub border: i32,
}

/// The arguments of `WebGl2RenderingContext::copy_tex_sub_image_2_d`, each by its name.
#[cfg_attr(rydshift, rydshift::host(arguments))]
pub struct WebGl2RenderingContextCopyTexSubImage2DArguments {
    pub target: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.canvas`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "canvas"))]
    pub fn canvas(&self) -> HtmlCanvasElementOrOffscreenCanvas {
        match self.absent {}
    }

    /// `WebGL2RenderingContext.drawingBufferWidth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "drawingBufferWidth"))]
    pub fn drawing_buffer_width(&self) -> i32 {
        match self.absent {}
    }

    /// `WebGL2RenderingContext.drawingBufferHeight`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "drawingBufferHeight"))]
    pub fn drawing_buffer_height(&self) -> i32 {
        match self.absent {}
    }

    /// `WebGL2RenderingContext.drawingBufferFormat`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WebGL2RenderingContext.drawingBufferFormat`).
    #[cfg_attr(rydshift, rydshift::host(getter = "drawingBufferFormat"))]
    pub fn drawing_buffer_format(
        &self,
        feature: crate::features::WebGl2RenderingContextDrawingBufferFormat,
    ) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.drawingBufferColorSpace`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.drawingBufferColorSpace`).
    #[cfg_attr(rydshift, rydshift::host(getter = "drawingBufferColorSpace"))]
    pub fn drawing_buffer_color_space(
        &self,
        feature: crate::features::WebGl2RenderingContextDrawingBufferColorSpace,
    ) -> PredefinedColorSpace {
        let _ = feature;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.drawingBufferColorSpace`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.drawingBufferColorSpace`).
    #[cfg_attr(rydshift, rydshift::host(setter = "drawingBufferColorSpace"))]
    pub fn set_drawing_buffer_color_space(
        &self,
        feature: crate::features::WebGl2RenderingContextDrawingBufferColorSpace,
        value: PredefinedColorSpace,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.unpackColorSpace`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.WebGL2RenderingContext.unpackColorSpace`).
    #[cfg_attr(rydshift, rydshift::host(getter = "unpackColorSpace"))]
    pub fn unpack_color_space(
        &self,
        feature: crate::features::WebGl2RenderingContextUnpackColorSpace,
    ) -> PredefinedColorSpace {
        let _ = feature;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.unpackColorSpace`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.WebGL2RenderingContext.unpackColorSpace`).
    #[cfg_attr(rydshift, rydshift::host(setter = "unpackColorSpace"))]
    pub fn set_unpack_color_space(
        &self,
        feature: crate::features::WebGl2RenderingContextUnpackColorSpace,
        value: PredefinedColorSpace,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getContextAttributes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getContextAttributes"))]
    pub fn get_context_attributes(&self) -> Option<WebGlContextAttributes> {
        match self.absent {}
    }

    /// `WebGL2RenderingContext.isContextLost`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "isContextLost"))]
    pub fn is_context_lost(&self) -> bool {
        match self.absent {}
    }
}
