// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The arguments of `WebGlRenderingContext::tex_sub_image_2_d_with_g_lenum_and_g_lint_and_g_lint_and_g_lint_and_g_lenum_and_g_lenum_and_tex_image_source`, each by its name.
#[cfg_attr(rydshift, rydshift::host(arguments))]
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
    #[cfg_attr(rydshift, rydshift::host(getter = "canvas"))]
    pub fn canvas(&self) -> HtmlCanvasElementOrOffscreenCanvas {
        match self.absent {}
    }

    /// `WebGLRenderingContext.drawingBufferWidth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "drawingBufferWidth"))]
    pub fn drawing_buffer_width(&self) -> i32 {
        match self.absent {}
    }

    /// `WebGLRenderingContext.drawingBufferHeight`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "drawingBufferHeight"))]
    pub fn drawing_buffer_height(&self) -> i32 {
        match self.absent {}
    }

    /// `WebGLRenderingContext.drawingBufferFormat`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WebGLRenderingContext.drawingBufferFormat`).
    #[cfg_attr(rydshift, rydshift::host(getter = "drawingBufferFormat"))]
    pub fn drawing_buffer_format(
        &self,
        feature: crate::features::WebGlRenderingContextDrawingBufferFormat,
    ) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `WebGLRenderingContext.drawingBufferColorSpace`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGLRenderingContext.drawingBufferColorSpace`).
    #[cfg_attr(rydshift, rydshift::host(getter = "drawingBufferColorSpace"))]
    pub fn drawing_buffer_color_space(
        &self,
        feature: crate::features::WebGlRenderingContextDrawingBufferColorSpace,
    ) -> PredefinedColorSpace {
        let _ = feature;
        match self.absent {}
    }

    /// `WebGLRenderingContext.drawingBufferColorSpace`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGLRenderingContext.drawingBufferColorSpace`).
    #[cfg_attr(rydshift, rydshift::host(setter = "drawingBufferColorSpace"))]
    pub fn set_drawing_buffer_color_space(
        &self,
        feature: crate::features::WebGlRenderingContextDrawingBufferColorSpace,
        value: PredefinedColorSpace,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `WebGLRenderingContext.unpackColorSpace`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.WebGLRenderingContext.unpackColorSpace`).
    #[cfg_attr(rydshift, rydshift::host(getter = "unpackColorSpace"))]
    pub fn unpack_color_space(
        &self,
        feature: crate::features::WebGlRenderingContextUnpackColorSpace,
    ) -> PredefinedColorSpace {
        let _ = feature;
        match self.absent {}
    }

    /// `WebGLRenderingContext.unpackColorSpace`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.WebGLRenderingContext.unpackColorSpace`).
    #[cfg_attr(rydshift, rydshift::host(setter = "unpackColorSpace"))]
    pub fn set_unpack_color_space(
        &self,
        feature: crate::features::WebGlRenderingContextUnpackColorSpace,
        value: PredefinedColorSpace,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getContextAttributes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getContextAttributes"))]
    pub fn get_context_attributes(&self) -> Option<WebGlContextAttributes> {
        match self.absent {}
    }

    /// `WebGLRenderingContext.isContextLost`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "isContextLost"))]
    pub fn is_context_lost(&self) -> bool {
        match self.absent {}
    }
}

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.getSupportedExtensions`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getSupportedExtensions"))]
    pub fn get_supported_extensions(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// `WebGLRenderingContext.getExtension`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getExtension", throws))]
    pub fn get_extension(&self, name: &str) -> Result<JsValue, JsError> {
        let _ = name;
        match self.absent {}
    }

    /// `WebGLRenderingContext.drawingBufferStorage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WebGLRenderingContext.drawingBufferStorage`).
    #[cfg_attr(rydshift, rydshift::host(method = "drawingBufferStorage"))]
    pub fn drawing_buffer_storage(
        &self,
        feature: crate::features::WebGlRenderingContextDrawingBufferStorage,
        sized_format: u32,
        width: u32,
        height: u32,
    ) {
        let _ = (feature, sized_format, width, height);
        match self.absent {}
    }

    /// `WebGLRenderingContext.activeTexture`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "activeTexture"))]
    pub fn active_texture(&self, texture: u32) {
        let _ = texture;
        match self.absent {}
    }

    /// `WebGLRenderingContext.attachShader`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "attachShader"))]
    pub fn attach_shader(&self, program: &WebGlProgram, shader: &WebGlShader) {
        let _ = (program, shader);
        match self.absent {}
    }

    /// `WebGLRenderingContext.bindAttribLocation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "bindAttribLocation"))]
    pub fn bind_attrib_location(&self, program: &WebGlProgram, index: u32, name: &str) {
        let _ = (program, index, name);
        match self.absent {}
    }

    /// `WebGLRenderingContext.bindBuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "bindBuffer"))]
    pub fn bind_buffer(&self, target: u32, buffer: Option<&WebGlBuffer>) {
        let _ = (target, buffer);
        match self.absent {}
    }

    /// `WebGLRenderingContext.bindFramebuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "bindFramebuffer"))]
    pub fn bind_framebuffer(&self, target: u32, framebuffer: Option<&WebGlFramebuffer>) {
        let _ = (target, framebuffer);
        match self.absent {}
    }

    /// `WebGLRenderingContext.bindRenderbuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "bindRenderbuffer"))]
    pub fn bind_renderbuffer(&self, target: u32, renderbuffer: Option<&WebGlRenderbuffer>) {
        let _ = (target, renderbuffer);
        match self.absent {}
    }

    /// `WebGLRenderingContext.bindTexture`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "bindTexture"))]
    pub fn bind_texture(&self, target: u32, texture: Option<&WebGlTexture>) {
        let _ = (target, texture);
        match self.absent {}
    }
}
