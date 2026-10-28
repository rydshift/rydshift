// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.getSupportedExtensions`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getSupportedExtensions"))]
    pub fn get_supported_extensions(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getExtension`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getExtension", throws))]
    pub fn get_extension(&self, name: &str) -> Result<JsValue, JsError> {
        let _ = name;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.drawingBufferStorage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WebGL2RenderingContext.drawingBufferStorage`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawingBufferStorage"))]
    pub fn drawing_buffer_storage(
        &self,
        feature: crate::web::sys::features::WebGl2RenderingContextDrawingBufferStorage,
        sized_format: u32,
        width: u32,
        height: u32,
    ) {
        let _ = (feature, sized_format, width, height);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.activeTexture`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "activeTexture"))]
    pub fn active_texture(&self, texture: u32) {
        let _ = texture;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.attachShader`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "attachShader"))]
    pub fn attach_shader(&self, program: &WebGlProgram, shader: &WebGlShader) {
        let _ = (program, shader);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.bindAttribLocation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bindAttribLocation"))]
    pub fn bind_attrib_location(&self, program: &WebGlProgram, index: u32, name: &str) {
        let _ = (program, index, name);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.bindBuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bindBuffer"))]
    pub fn bind_buffer(&self, target: u32, buffer: Option<&WebGlBuffer>) {
        let _ = (target, buffer);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.bindFramebuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bindFramebuffer"))]
    pub fn bind_framebuffer(&self, target: u32, framebuffer: Option<&WebGlFramebuffer>) {
        let _ = (target, framebuffer);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.bindRenderbuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bindRenderbuffer"))]
    pub fn bind_renderbuffer(&self, target: u32, renderbuffer: Option<&WebGlRenderbuffer>) {
        let _ = (target, renderbuffer);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.bindTexture`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bindTexture"))]
    pub fn bind_texture(&self, target: u32, texture: Option<&WebGlTexture>) {
        let _ = (target, texture);
        match self.absent {}
    }
}

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.blendColor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "blendColor"))]
    pub fn blend_color(&self, red: f32, green: f32, blue: f32, alpha: f32) {
        let _ = (red, green, blue, alpha);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.blendEquation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "blendEquation"))]
    pub fn blend_equation(&self, mode: u32) {
        let _ = mode;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.blendEquationSeparate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "blendEquationSeparate"))]
    pub fn blend_equation_separate(&self, mode_rgb: u32, mode_alpha: u32) {
        let _ = (mode_rgb, mode_alpha);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.blendFunc`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "blendFunc"))]
    pub fn blend_func(&self, sfactor: u32, dfactor: u32) {
        let _ = (sfactor, dfactor);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.blendFuncSeparate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "blendFuncSeparate"))]
    pub fn blend_func_separate(&self, src_rgb: u32, dst_rgb: u32, src_alpha: u32, dst_alpha: u32) {
        let _ = (src_rgb, dst_rgb, src_alpha, dst_alpha);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.checkFramebufferStatus`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "checkFramebufferStatus"))]
    pub fn check_framebuffer_status(&self, target: u32) -> u32 {
        let _ = target;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.clear`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clear"))]
    pub fn clear(&self, mask: u32) {
        let _ = mask;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.clearColor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearColor"))]
    pub fn clear_color(&self, red: f32, green: f32, blue: f32, alpha: f32) {
        let _ = (red, green, blue, alpha);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.clearDepth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearDepth"))]
    pub fn clear_depth(&self, depth: f32) {
        let _ = depth;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.clearStencil`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearStencil"))]
    pub fn clear_stencil(&self, s: i32) {
        let _ = s;
        match self.absent {}
    }
}
