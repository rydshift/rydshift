// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The arguments of `WebGlRenderingContext::compressed_tex_sub_image_2_d`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGlRenderingContextCompressedTexSubImage2DArguments<'a> {
    pub target: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub width: i32,
    pub height: i32,
    pub format: u32,
    pub data: &'a [u8],
}

/// The arguments of `WebGlRenderingContext::read_pixels`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGlRenderingContextReadPixelsArguments<'a> {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub format: u32,
    pub type_: u32,
    pub pixels: Option<&'a [u8]>,
}

/// The arguments of `WebGlRenderingContext::tex_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lint_and_g_lenum_and_g_lenum_and_array_buffer_view`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGlRenderingContextTexImage2DWidthHeightBorderPixelsArguments<'a> {
    pub target: u32,
    pub level: i32,
    pub internalformat: i32,
    pub width: i32,
    pub height: i32,
    pub border: i32,
    pub format: u32,
    pub type_: u32,
    pub pixels: Option<&'a [u8]>,
}

/// The arguments of `WebGlRenderingContext::tex_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lenum_and_g_lenum_and_tex_image_source`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGlRenderingContextTexImage2DSourceArguments {
    pub target: u32,
    pub level: i32,
    pub internalformat: i32,
    pub format: u32,
    pub type_: u32,
    pub source: TexImageSource,
}

/// The arguments of `WebGlRenderingContext::tex_sub_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lenum_and_array_buffer_view`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGlRenderingContextTexSubImage2DWidthHeightPixelsArguments<'a> {
    pub target: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub width: i32,
    pub height: i32,
    pub format: u32,
    pub type_: u32,
    pub pixels: Option<&'a [u8]>,
}

/// The arguments of `WebGlRenderingContext::tex_sub_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lenum_and_g_lenum_and_tex_image_source`, each by its name.
#[cfg_attr(rydshift, rydshift_tool::web(arguments))]
pub struct WebGlRenderingContextTexSubImage2DSourceArguments {
    pub target: u32,
    pub level: i32,
    pub xoffset: i32,
    pub yoffset: i32,
    pub format: u32,
    pub type_: u32,
    pub source: TexImageSource,
}

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.canvas`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "canvas"))]
    pub fn canvas(&self) -> HtmlCanvasElementOrOffscreenCanvas {
        match self.absent {}
    }

    /// `WebGLRenderingContext.drawingBufferWidth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "drawingBufferWidth"))]
    pub fn drawing_buffer_width(&self) -> i32 {
        match self.absent {}
    }

    /// `WebGLRenderingContext.drawingBufferHeight`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "drawingBufferHeight"))]
    pub fn drawing_buffer_height(&self) -> i32 {
        match self.absent {}
    }

    /// `WebGLRenderingContext.drawingBufferFormat`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WebGLRenderingContext.drawingBufferFormat`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "drawingBufferFormat"))]
    pub fn drawing_buffer_format(
        &self,
        feature: crate::web::sys::features::WebGlRenderingContextDrawingBufferFormat,
    ) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `WebGLRenderingContext.drawingBufferColorSpace`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGLRenderingContext.drawingBufferColorSpace`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "drawingBufferColorSpace"))]
    pub fn drawing_buffer_color_space(
        &self,
        feature: crate::web::sys::features::WebGlRenderingContextDrawingBufferColorSpace,
    ) -> PredefinedColorSpace {
        let _ = feature;
        match self.absent {}
    }

    /// `WebGLRenderingContext.drawingBufferColorSpace`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGLRenderingContext.drawingBufferColorSpace`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "drawingBufferColorSpace"))]
    pub fn set_drawing_buffer_color_space(
        &self,
        feature: crate::web::sys::features::WebGlRenderingContextDrawingBufferColorSpace,
        value: PredefinedColorSpace,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `WebGLRenderingContext.unpackColorSpace`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.WebGLRenderingContext.unpackColorSpace`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "unpackColorSpace"))]
    pub fn unpack_color_space(
        &self,
        feature: crate::web::sys::features::WebGlRenderingContextUnpackColorSpace,
    ) -> PredefinedColorSpace {
        let _ = feature;
        match self.absent {}
    }

    /// `WebGLRenderingContext.unpackColorSpace`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.WebGLRenderingContext.unpackColorSpace`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "unpackColorSpace"))]
    pub fn set_unpack_color_space(
        &self,
        feature: crate::web::sys::features::WebGlRenderingContextUnpackColorSpace,
        value: PredefinedColorSpace,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getContextAttributes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getContextAttributes"))]
    pub fn get_context_attributes(&self) -> Option<WebGlContextAttributes> {
        match self.absent {}
    }

    /// `WebGLRenderingContext.isContextLost`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isContextLost"))]
    pub fn is_context_lost(&self) -> bool {
        match self.absent {}
    }
}
