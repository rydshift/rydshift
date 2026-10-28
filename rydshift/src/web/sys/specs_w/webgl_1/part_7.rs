// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.getFramebufferAttachmentParameter`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getFramebufferAttachmentParameter", throws)
    )]
    pub fn get_framebuffer_attachment_parameter(
        &self,
        target: u32,
        attachment: u32,
        pname: u32,
    ) -> Result<JsValue, JsError> {
        let _ = (target, attachment, pname);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getProgramParameter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getProgramParameter"))]
    pub fn get_program_parameter(&self, program: &WebGlProgram, pname: u32) -> JsValue {
        let _ = (program, pname);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getProgramInfoLog`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getProgramInfoLog"))]
    pub fn get_program_info_log(&self, program: &WebGlProgram) -> Option<String> {
        let _ = program;
        match self.absent {}
    }

    /// `WebGLRenderingContext.getRenderbufferParameter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getRenderbufferParameter"))]
    pub fn get_renderbuffer_parameter(&self, target: u32, pname: u32) -> JsValue {
        let _ = (target, pname);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getShaderParameter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getShaderParameter"))]
    pub fn get_shader_parameter(&self, shader: &WebGlShader, pname: u32) -> JsValue {
        let _ = (shader, pname);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getShaderPrecisionFormat`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getShaderPrecisionFormat"))]
    pub fn get_shader_precision_format(
        &self,
        shadertype: u32,
        precisiontype: u32,
    ) -> Option<WebGlShaderPrecisionFormat> {
        let _ = (shadertype, precisiontype);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getShaderInfoLog`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getShaderInfoLog"))]
    pub fn get_shader_info_log(&self, shader: &WebGlShader) -> Option<String> {
        let _ = shader;
        match self.absent {}
    }

    /// `WebGLRenderingContext.getShaderSource`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getShaderSource"))]
    pub fn get_shader_source(&self, shader: &WebGlShader) -> Option<String> {
        let _ = shader;
        match self.absent {}
    }

    /// `WebGLRenderingContext.getTexParameter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getTexParameter"))]
    pub fn get_tex_parameter(&self, target: u32, pname: u32) -> JsValue {
        let _ = (target, pname);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getUniform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getUniform"))]
    pub fn get_uniform(&self, program: &WebGlProgram, location: &WebGlUniformLocation) -> JsValue {
        let _ = (program, location);
        match self.absent {}
    }
}

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.getUniformLocation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getUniformLocation"))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getVertexAttrib", throws))]
    pub fn get_vertex_attrib(&self, index: u32, pname: u32) -> Result<JsValue, JsError> {
        let _ = (index, pname);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getVertexAttribOffset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getVertexAttribOffset"))]
    pub fn get_vertex_attrib_offset(&self, index: u32, pname: u32) -> i64 {
        let _ = (index, pname);
        match self.absent {}
    }

    /// `WebGLRenderingContext.hint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "hint"))]
    pub fn hint(&self, target: u32, mode: u32) {
        let _ = (target, mode);
        match self.absent {}
    }

    /// `WebGLRenderingContext.isBuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isBuffer"))]
    pub fn is_buffer(&self, buffer: Option<&WebGlBuffer>) -> bool {
        let _ = buffer;
        match self.absent {}
    }

    /// `WebGLRenderingContext.isEnabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isEnabled"))]
    pub fn is_enabled(&self, cap: u32) -> bool {
        let _ = cap;
        match self.absent {}
    }

    /// `WebGLRenderingContext.isFramebuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isFramebuffer"))]
    pub fn is_framebuffer(&self, framebuffer: Option<&WebGlFramebuffer>) -> bool {
        let _ = framebuffer;
        match self.absent {}
    }

    /// `WebGLRenderingContext.isProgram`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isProgram"))]
    pub fn is_program(&self, program: Option<&WebGlProgram>) -> bool {
        let _ = program;
        match self.absent {}
    }

    /// `WebGLRenderingContext.isRenderbuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isRenderbuffer"))]
    pub fn is_renderbuffer(&self, renderbuffer: Option<&WebGlRenderbuffer>) -> bool {
        let _ = renderbuffer;
        match self.absent {}
    }

    /// `WebGLRenderingContext.isShader`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isShader"))]
    pub fn is_shader(&self, shader: Option<&WebGlShader>) -> bool {
        let _ = shader;
        match self.absent {}
    }
}
