// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.colorMask`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "colorMask"))]
    pub fn color_mask(&self, red: bool, green: bool, blue: bool, alpha: bool) {
        let _ = (red, green, blue, alpha);
        match self.absent {}
    }

    /// `WebGLRenderingContext.compileShader`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "compileShader"))]
    pub fn compile_shader(&self, shader: &WebGlShader) {
        let _ = shader;
        match self.absent {}
    }

    /// `WebGLRenderingContext.copyTexImage2D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "copyTexImage2D"))]
    pub fn copy_tex_image_2_d(&self, arguments: WebGlRenderingContextCopyTexImage2DArguments) {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGLRenderingContext.copyTexSubImage2D`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "copyTexSubImage2D"))]
    pub fn copy_tex_sub_image_2_d(
        &self,
        arguments: WebGlRenderingContextCopyTexSubImage2DArguments,
    ) {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGLRenderingContext.createBuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createBuffer"))]
    pub fn create_buffer(&self) -> WebGlBuffer {
        match self.absent {}
    }

    /// `WebGLRenderingContext.createFramebuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createFramebuffer"))]
    pub fn create_framebuffer(&self) -> WebGlFramebuffer {
        match self.absent {}
    }

    /// `WebGLRenderingContext.createProgram`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createProgram"))]
    pub fn create_program(&self) -> WebGlProgram {
        match self.absent {}
    }

    /// `WebGLRenderingContext.createRenderbuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createRenderbuffer"))]
    pub fn create_renderbuffer(&self) -> WebGlRenderbuffer {
        match self.absent {}
    }

    /// `WebGLRenderingContext.createShader`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createShader"))]
    pub fn create_shader(&self, type_: u32) -> Option<WebGlShader> {
        let _ = type_;
        match self.absent {}
    }

    /// `WebGLRenderingContext.createTexture`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createTexture"))]
    pub fn create_texture(&self) -> WebGlTexture {
        match self.absent {}
    }
}

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.cullFace`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "cullFace"))]
    pub fn cull_face(&self, mode: u32) {
        let _ = mode;
        match self.absent {}
    }

    /// `WebGLRenderingContext.deleteBuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteBuffer"))]
    pub fn delete_buffer(&self, buffer: Option<&WebGlBuffer>) {
        let _ = buffer;
        match self.absent {}
    }

    /// `WebGLRenderingContext.deleteFramebuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteFramebuffer"))]
    pub fn delete_framebuffer(&self, framebuffer: Option<&WebGlFramebuffer>) {
        let _ = framebuffer;
        match self.absent {}
    }

    /// `WebGLRenderingContext.deleteProgram`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteProgram"))]
    pub fn delete_program(&self, program: Option<&WebGlProgram>) {
        let _ = program;
        match self.absent {}
    }

    /// `WebGLRenderingContext.deleteRenderbuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteRenderbuffer"))]
    pub fn delete_renderbuffer(&self, renderbuffer: Option<&WebGlRenderbuffer>) {
        let _ = renderbuffer;
        match self.absent {}
    }

    /// `WebGLRenderingContext.deleteShader`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteShader"))]
    pub fn delete_shader(&self, shader: Option<&WebGlShader>) {
        let _ = shader;
        match self.absent {}
    }

    /// `WebGLRenderingContext.deleteTexture`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteTexture"))]
    pub fn delete_texture(&self, texture: Option<&WebGlTexture>) {
        let _ = texture;
        match self.absent {}
    }

    /// `WebGLRenderingContext.depthFunc`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "depthFunc"))]
    pub fn depth_func(&self, func: u32) {
        let _ = func;
        match self.absent {}
    }

    /// `WebGLRenderingContext.depthMask`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "depthMask"))]
    pub fn depth_mask(&self, flag: bool) {
        let _ = flag;
        match self.absent {}
    }

    /// `WebGLRenderingContext.depthRange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "depthRange"))]
    pub fn depth_range(&self, z_near: f32, z_far: f32) {
        let _ = (z_near, z_far);
        match self.absent {}
    }
}
