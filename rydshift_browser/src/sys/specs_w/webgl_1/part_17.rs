// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.cullFace`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "cullFace"))]
    pub fn cull_face(&self, mode: u32) {
        let _ = mode;
        match self.absent {}
    }

    /// `WebGLRenderingContext.deleteBuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "deleteBuffer"))]
    pub fn delete_buffer(&self, buffer: Option<&WebGlBuffer>) {
        let _ = buffer;
        match self.absent {}
    }

    /// `WebGLRenderingContext.deleteFramebuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "deleteFramebuffer"))]
    pub fn delete_framebuffer(&self, framebuffer: Option<&WebGlFramebuffer>) {
        let _ = framebuffer;
        match self.absent {}
    }

    /// `WebGLRenderingContext.deleteProgram`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "deleteProgram"))]
    pub fn delete_program(&self, program: Option<&WebGlProgram>) {
        let _ = program;
        match self.absent {}
    }

    /// `WebGLRenderingContext.deleteRenderbuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "deleteRenderbuffer"))]
    pub fn delete_renderbuffer(&self, renderbuffer: Option<&WebGlRenderbuffer>) {
        let _ = renderbuffer;
        match self.absent {}
    }

    /// `WebGLRenderingContext.deleteShader`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "deleteShader"))]
    pub fn delete_shader(&self, shader: Option<&WebGlShader>) {
        let _ = shader;
        match self.absent {}
    }

    /// `WebGLRenderingContext.deleteTexture`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "deleteTexture"))]
    pub fn delete_texture(&self, texture: Option<&WebGlTexture>) {
        let _ = texture;
        match self.absent {}
    }

    /// `WebGLRenderingContext.depthFunc`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "depthFunc"))]
    pub fn depth_func(&self, func: u32) {
        let _ = func;
        match self.absent {}
    }

    /// `WebGLRenderingContext.depthMask`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "depthMask"))]
    pub fn depth_mask(&self, flag: bool) {
        let _ = flag;
        match self.absent {}
    }

    /// `WebGLRenderingContext.depthRange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "depthRange"))]
    pub fn depth_range(&self, z_near: f32, z_far: f32) {
        let _ = (z_near, z_far);
        match self.absent {}
    }
}

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.detachShader`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "detachShader"))]
    pub fn detach_shader(&self, program: &WebGlProgram, shader: &WebGlShader) {
        let _ = (program, shader);
        match self.absent {}
    }

    /// `WebGLRenderingContext.disable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "disable"))]
    pub fn disable(&self, cap: u32) {
        let _ = cap;
        match self.absent {}
    }

    /// `WebGLRenderingContext.disableVertexAttribArray`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "disableVertexAttribArray"))]
    pub fn disable_vertex_attrib_array(&self, index: u32) {
        let _ = index;
        match self.absent {}
    }

    /// `WebGLRenderingContext.drawArrays`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "drawArrays"))]
    pub fn draw_arrays(&self, mode: u32, first: i32, count: i32) {
        let _ = (mode, first, count);
        match self.absent {}
    }

    /// `WebGLRenderingContext.drawElements`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "drawElements"))]
    pub fn draw_elements(&self, mode: u32, count: i32, type_: u32, offset: i64) {
        let _ = (mode, count, type_, offset);
        match self.absent {}
    }

    /// `WebGLRenderingContext.enable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "enable"))]
    pub fn enable(&self, cap: u32) {
        let _ = cap;
        match self.absent {}
    }

    /// `WebGLRenderingContext.enableVertexAttribArray`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "enableVertexAttribArray"))]
    pub fn enable_vertex_attrib_array(&self, index: u32) {
        let _ = index;
        match self.absent {}
    }

    /// `WebGLRenderingContext.finish`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "finish"))]
    pub fn finish(&self) {
        match self.absent {}
    }

    /// `WebGLRenderingContext.flush`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "flush"))]
    pub fn flush(&self) {
        match self.absent {}
    }

    /// `WebGLRenderingContext.framebufferRenderbuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "framebufferRenderbuffer"))]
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
