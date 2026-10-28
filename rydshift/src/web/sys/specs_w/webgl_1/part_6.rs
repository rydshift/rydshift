// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.detachShader`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "detachShader"))]
    pub fn detach_shader(&self, program: &WebGlProgram, shader: &WebGlShader) {
        let _ = (program, shader);
        match self.absent {}
    }

    /// `WebGLRenderingContext.disable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "disable"))]
    pub fn disable(&self, cap: u32) {
        let _ = cap;
        match self.absent {}
    }

    /// `WebGLRenderingContext.disableVertexAttribArray`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "disableVertexAttribArray"))]
    pub fn disable_vertex_attrib_array(&self, index: u32) {
        let _ = index;
        match self.absent {}
    }

    /// `WebGLRenderingContext.drawArrays`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawArrays"))]
    pub fn draw_arrays(&self, mode: u32, first: i32, count: i32) {
        let _ = (mode, first, count);
        match self.absent {}
    }

    /// `WebGLRenderingContext.drawElements`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawElements"))]
    pub fn draw_elements(&self, mode: u32, count: i32, type_: u32, offset: i64) {
        let _ = (mode, count, type_, offset);
        match self.absent {}
    }

    /// `WebGLRenderingContext.enable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "enable"))]
    pub fn enable(&self, cap: u32) {
        let _ = cap;
        match self.absent {}
    }

    /// `WebGLRenderingContext.enableVertexAttribArray`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "enableVertexAttribArray"))]
    pub fn enable_vertex_attrib_array(&self, index: u32) {
        let _ = index;
        match self.absent {}
    }

    /// `WebGLRenderingContext.finish`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "finish"))]
    pub fn finish(&self) {
        match self.absent {}
    }

    /// `WebGLRenderingContext.flush`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "flush"))]
    pub fn flush(&self) {
        match self.absent {}
    }

    /// `WebGLRenderingContext.framebufferRenderbuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "framebufferRenderbuffer"))]
    pub fn framebuffer_renderbuffer(
        &self,
        target: u32,
        attachment: u32,
        renderbuffertarget: u32,
        renderbuffer: Option<&WebGlRenderbuffer>,
    ) {
        let _ = (target, attachment, renderbuffertarget, renderbuffer);
        match self.absent {}
    }
}

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.framebufferTexture2D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "framebufferTexture2D"))]
    pub fn framebuffer_texture_2_d(
        &self,
        target: u32,
        attachment: u32,
        textarget: u32,
        texture: Option<&WebGlTexture>,
        level: i32,
    ) {
        let _ = (target, attachment, textarget, texture, level);
        match self.absent {}
    }

    /// `WebGLRenderingContext.frontFace`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "frontFace"))]
    pub fn front_face(&self, mode: u32) {
        let _ = mode;
        match self.absent {}
    }

    /// `WebGLRenderingContext.generateMipmap`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "generateMipmap"))]
    pub fn generate_mipmap(&self, target: u32) {
        let _ = target;
        match self.absent {}
    }

    /// `WebGLRenderingContext.getActiveAttrib`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getActiveAttrib"))]
    pub fn get_active_attrib(&self, program: &WebGlProgram, index: u32) -> Option<WebGlActiveInfo> {
        let _ = (program, index);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getActiveUniform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getActiveUniform"))]
    pub fn get_active_uniform(
        &self,
        program: &WebGlProgram,
        index: u32,
    ) -> Option<WebGlActiveInfo> {
        let _ = (program, index);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getAttachedShaders`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAttachedShaders"))]
    pub fn get_attached_shaders(&self, program: &WebGlProgram) -> Option<Vec<WebGlShader>> {
        let _ = program;
        match self.absent {}
    }

    /// `WebGLRenderingContext.getAttribLocation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAttribLocation"))]
    pub fn get_attrib_location(&self, program: &WebGlProgram, name: &str) -> i32 {
        let _ = (program, name);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getBufferParameter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getBufferParameter"))]
    pub fn get_buffer_parameter(&self, target: u32, pname: u32) -> JsValue {
        let _ = (target, pname);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getParameter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getParameter", throws))]
    pub fn get_parameter(&self, pname: u32) -> Result<JsValue, JsError> {
        let _ = pname;
        match self.absent {}
    }

    /// `WebGLRenderingContext.getError`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getError"))]
    pub fn get_error(&self) -> u32 {
        match self.absent {}
    }
}
