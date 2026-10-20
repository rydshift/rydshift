// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.framebufferTexture2D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "framebufferTexture2D"))]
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
    #[cfg_attr(rydshift, rydshift::host(method = "frontFace"))]
    pub fn front_face(&self, mode: u32) {
        let _ = mode;
        match self.absent {}
    }

    /// `WebGLRenderingContext.generateMipmap`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "generateMipmap"))]
    pub fn generate_mipmap(&self, target: u32) {
        let _ = target;
        match self.absent {}
    }

    /// `WebGLRenderingContext.getActiveAttrib`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getActiveAttrib"))]
    pub fn get_active_attrib(&self, program: &WebGlProgram, index: u32) -> Option<WebGlActiveInfo> {
        let _ = (program, index);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getActiveUniform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getActiveUniform"))]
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
    #[cfg_attr(rydshift, rydshift::host(method = "getAttachedShaders"))]
    pub fn get_attached_shaders(&self, program: &WebGlProgram) -> Option<Vec<WebGlShader>> {
        let _ = program;
        match self.absent {}
    }

    /// `WebGLRenderingContext.getAttribLocation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getAttribLocation"))]
    pub fn get_attrib_location(&self, program: &WebGlProgram, name: &str) -> i32 {
        let _ = (program, name);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getBufferParameter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getBufferParameter"))]
    pub fn get_buffer_parameter(&self, target: u32, pname: u32) -> JsValue {
        let _ = (target, pname);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getParameter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getParameter", throws))]
    pub fn get_parameter(&self, pname: u32) -> Result<JsValue, JsError> {
        let _ = pname;
        match self.absent {}
    }

    /// `WebGLRenderingContext.getError`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getError"))]
    pub fn get_error(&self) -> u32 {
        match self.absent {}
    }
}

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.getFramebufferAttachmentParameter`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "getFramebufferAttachmentParameter", throws)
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
    #[cfg_attr(rydshift, rydshift::host(method = "getProgramParameter"))]
    pub fn get_program_parameter(&self, program: &WebGlProgram, pname: u32) -> JsValue {
        let _ = (program, pname);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getProgramInfoLog`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getProgramInfoLog"))]
    pub fn get_program_info_log(&self, program: &WebGlProgram) -> Option<String> {
        let _ = program;
        match self.absent {}
    }

    /// `WebGLRenderingContext.getRenderbufferParameter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getRenderbufferParameter"))]
    pub fn get_renderbuffer_parameter(&self, target: u32, pname: u32) -> JsValue {
        let _ = (target, pname);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getShaderParameter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getShaderParameter"))]
    pub fn get_shader_parameter(&self, shader: &WebGlShader, pname: u32) -> JsValue {
        let _ = (shader, pname);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getShaderPrecisionFormat`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getShaderPrecisionFormat"))]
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
    #[cfg_attr(rydshift, rydshift::host(method = "getShaderInfoLog"))]
    pub fn get_shader_info_log(&self, shader: &WebGlShader) -> Option<String> {
        let _ = shader;
        match self.absent {}
    }

    /// `WebGLRenderingContext.getShaderSource`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getShaderSource"))]
    pub fn get_shader_source(&self, shader: &WebGlShader) -> Option<String> {
        let _ = shader;
        match self.absent {}
    }

    /// `WebGLRenderingContext.getTexParameter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getTexParameter"))]
    pub fn get_tex_parameter(&self, target: u32, pname: u32) -> JsValue {
        let _ = (target, pname);
        match self.absent {}
    }

    /// `WebGLRenderingContext.getUniform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getUniform"))]
    pub fn get_uniform(&self, program: &WebGlProgram, location: &WebGlUniformLocation) -> JsValue {
        let _ = (program, location);
        match self.absent {}
    }
}
