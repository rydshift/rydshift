// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.getUniformLocation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getUniformLocation"))]
    pub fn get_uniform_location(
        &self,
        program: &WebGlProgram,
        name: &str,
    ) -> Option<WebGlUniformLocation> {
        let _ = (program, name);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getVertexAttrib`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getVertexAttrib", throws))]
    pub fn get_vertex_attrib(&self, index: u32, pname: u32) -> Result<JsValue, JsError> {
        let _ = (index, pname);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getVertexAttribOffset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getVertexAttribOffset"))]
    pub fn get_vertex_attrib_offset(&self, index: u32, pname: u32) -> i64 {
        let _ = (index, pname);
        match self.absent {}
    }

    /// `WebGLRenderingContext.hint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "hint"))]
    pub fn hint(&self, target: u32, mode: u32) {
        let _ = (target, mode);
        match self.absent {}
    }

    /// `WebGLRenderingContext.isBuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "isBuffer"))]
    pub fn is_buffer(&self, buffer: Option<&WebGlBuffer>) -> bool {
        let _ = buffer;
        match self.absent {}
    }

    /// `WebGLRenderingContext.isEnabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "isEnabled"))]
    pub fn is_enabled(&self, cap: u32) -> bool {
        let _ = cap;
        match self.absent {}
    }

    /// `WebGLRenderingContext.isFramebuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "isFramebuffer"))]
    pub fn is_framebuffer(&self, framebuffer: Option<&WebGlFramebuffer>) -> bool {
        let _ = framebuffer;
        match self.absent {}
    }

    /// `WebGLRenderingContext.isProgram`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "isProgram"))]
    pub fn is_program(&self, program: Option<&WebGlProgram>) -> bool {
        let _ = program;
        match self.absent {}
    }

    /// `WebGLRenderingContext.isRenderbuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "isRenderbuffer"))]
    pub fn is_renderbuffer(&self, renderbuffer: Option<&WebGlRenderbuffer>) -> bool {
        let _ = renderbuffer;
        match self.absent {}
    }

    /// `WebGLRenderingContext.isShader`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "isShader"))]
    pub fn is_shader(&self, shader: Option<&WebGlShader>) -> bool {
        let _ = shader;
        match self.absent {}
    }
}

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.isTexture`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "isTexture"))]
    pub fn is_texture(&self, texture: Option<&WebGlTexture>) -> bool {
        let _ = texture;
        match self.absent {}
    }

    /// `WebGLRenderingContext.lineWidth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "lineWidth"))]
    pub fn line_width(&self, width: f32) {
        let _ = width;
        match self.absent {}
    }

    /// `WebGLRenderingContext.linkProgram`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "linkProgram"))]
    pub fn link_program(&self, program: &WebGlProgram) {
        let _ = program;
        match self.absent {}
    }

    /// `WebGLRenderingContext.pixelStorei`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "pixelStorei"))]
    pub fn pixel_storei(&self, pname: u32, param: i32) {
        let _ = (pname, param);
        match self.absent {}
    }

    /// `WebGLRenderingContext.polygonOffset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "polygonOffset"))]
    pub fn polygon_offset(&self, factor: f32, units: f32) {
        let _ = (factor, units);
        match self.absent {}
    }

    /// `WebGLRenderingContext.renderbufferStorage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "renderbufferStorage"))]
    pub fn renderbuffer_storage(&self, target: u32, internalformat: u32, width: i32, height: i32) {
        let _ = (target, internalformat, width, height);
        match self.absent {}
    }

    /// `WebGLRenderingContext.sampleCoverage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "sampleCoverage"))]
    pub fn sample_coverage(&self, value: f32, invert: bool) {
        let _ = (value, invert);
        match self.absent {}
    }

    /// `WebGLRenderingContext.scissor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "scissor"))]
    pub fn scissor(&self, x: i32, y: i32, width: i32, height: i32) {
        let _ = (x, y, width, height);
        match self.absent {}
    }

    /// `WebGLRenderingContext.shaderSource`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "shaderSource"))]
    pub fn shader_source(&self, shader: &WebGlShader, source: &str) {
        let _ = (shader, source);
        match self.absent {}
    }

    /// `WebGLRenderingContext.stencilFunc`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "stencilFunc"))]
    pub fn stencil_func(&self, func: u32, ref_: i32, mask: u32) {
        let _ = (func, ref_, mask);
        match self.absent {}
    }
}
