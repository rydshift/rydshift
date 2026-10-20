// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.blendColor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "blendColor"))]
    pub fn blend_color(&self, red: f32, green: f32, blue: f32, alpha: f32) {
        let _ = (red, green, blue, alpha);
        match self.absent {}
    }

    /// `WebGLRenderingContext.blendEquation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "blendEquation"))]
    pub fn blend_equation(&self, mode: u32) {
        let _ = mode;
        match self.absent {}
    }

    /// `WebGLRenderingContext.blendEquationSeparate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "blendEquationSeparate"))]
    pub fn blend_equation_separate(&self, mode_rgb: u32, mode_alpha: u32) {
        let _ = (mode_rgb, mode_alpha);
        match self.absent {}
    }

    /// `WebGLRenderingContext.blendFunc`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "blendFunc"))]
    pub fn blend_func(&self, sfactor: u32, dfactor: u32) {
        let _ = (sfactor, dfactor);
        match self.absent {}
    }

    /// `WebGLRenderingContext.blendFuncSeparate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "blendFuncSeparate"))]
    pub fn blend_func_separate(&self, src_rgb: u32, dst_rgb: u32, src_alpha: u32, dst_alpha: u32) {
        let _ = (src_rgb, dst_rgb, src_alpha, dst_alpha);
        match self.absent {}
    }

    /// `WebGLRenderingContext.checkFramebufferStatus`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "checkFramebufferStatus"))]
    pub fn check_framebuffer_status(&self, target: u32) -> u32 {
        let _ = target;
        match self.absent {}
    }

    /// `WebGLRenderingContext.clear`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "clear"))]
    pub fn clear(&self, mask: u32) {
        let _ = mask;
        match self.absent {}
    }

    /// `WebGLRenderingContext.clearColor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "clearColor"))]
    pub fn clear_color(&self, red: f32, green: f32, blue: f32, alpha: f32) {
        let _ = (red, green, blue, alpha);
        match self.absent {}
    }

    /// `WebGLRenderingContext.clearDepth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "clearDepth"))]
    pub fn clear_depth(&self, depth: f32) {
        let _ = depth;
        match self.absent {}
    }

    /// `WebGLRenderingContext.clearStencil`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "clearStencil"))]
    pub fn clear_stencil(&self, s: i32) {
        let _ = s;
        match self.absent {}
    }
}

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.colorMask`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "colorMask"))]
    pub fn color_mask(&self, red: bool, green: bool, blue: bool, alpha: bool) {
        let _ = (red, green, blue, alpha);
        match self.absent {}
    }

    /// `WebGLRenderingContext.compileShader`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "compileShader"))]
    pub fn compile_shader(&self, shader: &WebGlShader) {
        let _ = shader;
        match self.absent {}
    }

    /// `WebGLRenderingContext.copyTexImage2D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "copyTexImage2D"))]
    pub fn copy_tex_image_2_d(&self, arguments: WebGlRenderingContextCopyTexImage2DArguments) {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGLRenderingContext.copyTexSubImage2D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "copyTexSubImage2D"))]
    pub fn copy_tex_sub_image_2_d(
        &self,
        arguments: WebGlRenderingContextCopyTexSubImage2DArguments,
    ) {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGLRenderingContext.createBuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "createBuffer"))]
    pub fn create_buffer(&self) -> WebGlBuffer {
        match self.absent {}
    }

    /// `WebGLRenderingContext.createFramebuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "createFramebuffer"))]
    pub fn create_framebuffer(&self) -> WebGlFramebuffer {
        match self.absent {}
    }

    /// `WebGLRenderingContext.createProgram`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "createProgram"))]
    pub fn create_program(&self) -> WebGlProgram {
        match self.absent {}
    }

    /// `WebGLRenderingContext.createRenderbuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "createRenderbuffer"))]
    pub fn create_renderbuffer(&self) -> WebGlRenderbuffer {
        match self.absent {}
    }

    /// `WebGLRenderingContext.createShader`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "createShader"))]
    pub fn create_shader(&self, type_: u32) -> Option<WebGlShader> {
        let _ = type_;
        match self.absent {}
    }

    /// `WebGLRenderingContext.createTexture`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "createTexture"))]
    pub fn create_texture(&self) -> WebGlTexture {
        match self.absent {}
    }
}
