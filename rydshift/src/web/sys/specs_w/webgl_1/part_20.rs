// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.getFramebufferAttachmentParameter`.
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

    /// `WebGL2RenderingContext.getProgramParameter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getProgramParameter"))]
    pub fn get_program_parameter(&self, program: &WebGlProgram, pname: u32) -> JsValue {
        let _ = (program, pname);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getProgramInfoLog`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getProgramInfoLog"))]
    pub fn get_program_info_log(&self, program: &WebGlProgram) -> Option<String> {
        let _ = program;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getRenderbufferParameter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getRenderbufferParameter"))]
    pub fn get_renderbuffer_parameter(&self, target: u32, pname: u32) -> JsValue {
        let _ = (target, pname);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getShaderParameter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getShaderParameter"))]
    pub fn get_shader_parameter(&self, shader: &WebGlShader, pname: u32) -> JsValue {
        let _ = (shader, pname);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getShaderPrecisionFormat`.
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

    /// `WebGL2RenderingContext.getShaderInfoLog`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getShaderInfoLog"))]
    pub fn get_shader_info_log(&self, shader: &WebGlShader) -> Option<String> {
        let _ = shader;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getShaderSource`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getShaderSource"))]
    pub fn get_shader_source(&self, shader: &WebGlShader) -> Option<String> {
        let _ = shader;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getTexParameter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getTexParameter"))]
    pub fn get_tex_parameter(&self, target: u32, pname: u32) -> JsValue {
        let _ = (target, pname);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getUniform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getUniform"))]
    pub fn get_uniform(&self, program: &WebGlProgram, location: &WebGlUniformLocation) -> JsValue {
        let _ = (program, location);
        match self.absent {}
    }
}

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.getUniformLocation`.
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

    /// `WebGL2RenderingContext.getVertexAttrib`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getVertexAttrib", throws))]
    pub fn get_vertex_attrib(&self, index: u32, pname: u32) -> Result<JsValue, JsError> {
        let _ = (index, pname);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getVertexAttribOffset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getVertexAttribOffset"))]
    pub fn get_vertex_attrib_offset(&self, index: u32, pname: u32) -> i64 {
        let _ = (index, pname);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.hint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "hint"))]
    pub fn hint(&self, target: u32, mode: u32) {
        let _ = (target, mode);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.isBuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isBuffer"))]
    pub fn is_buffer(&self, buffer: Option<&WebGlBuffer>) -> bool {
        let _ = buffer;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.isEnabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isEnabled"))]
    pub fn is_enabled(&self, cap: u32) -> bool {
        let _ = cap;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.isFramebuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isFramebuffer"))]
    pub fn is_framebuffer(&self, framebuffer: Option<&WebGlFramebuffer>) -> bool {
        let _ = framebuffer;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.isProgram`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isProgram"))]
    pub fn is_program(&self, program: Option<&WebGlProgram>) -> bool {
        let _ = program;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.isRenderbuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isRenderbuffer"))]
    pub fn is_renderbuffer(&self, renderbuffer: Option<&WebGlRenderbuffer>) -> bool {
        let _ = renderbuffer;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.isShader`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isShader"))]
    pub fn is_shader(&self, shader: Option<&WebGlShader>) -> bool {
        let _ = shader;
        match self.absent {}
    }
}
