// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.stencilFuncSeparate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "stencilFuncSeparate"))]
    pub fn stencil_func_separate(&self, face: u32, func: u32, ref_: i32, mask: u32) {
        let _ = (face, func, ref_, mask);
        match self.absent {}
    }

    /// `WebGLRenderingContext.stencilMask`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "stencilMask"))]
    pub fn stencil_mask(&self, mask: u32) {
        let _ = mask;
        match self.absent {}
    }

    /// `WebGLRenderingContext.stencilMaskSeparate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "stencilMaskSeparate"))]
    pub fn stencil_mask_separate(&self, face: u32, mask: u32) {
        let _ = (face, mask);
        match self.absent {}
    }

    /// `WebGLRenderingContext.stencilOp`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "stencilOp"))]
    pub fn stencil_op(&self, fail: u32, zfail: u32, zpass: u32) {
        let _ = (fail, zfail, zpass);
        match self.absent {}
    }

    /// `WebGLRenderingContext.stencilOpSeparate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "stencilOpSeparate"))]
    pub fn stencil_op_separate(&self, face: u32, fail: u32, zfail: u32, zpass: u32) {
        let _ = (face, fail, zfail, zpass);
        match self.absent {}
    }

    /// `WebGLRenderingContext.texParameterf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "texParameterf"))]
    pub fn tex_parameterf(&self, target: u32, pname: u32, param: f32) {
        let _ = (target, pname, param);
        match self.absent {}
    }

    /// `WebGLRenderingContext.texParameteri`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "texParameteri"))]
    pub fn tex_parameteri(&self, target: u32, pname: u32, param: i32) {
        let _ = (target, pname, param);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform1f`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "uniform1f"))]
    pub fn uniform_1_f(&self, location: Option<&WebGlUniformLocation>, x: f32) {
        let _ = (location, x);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform2f`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "uniform2f"))]
    pub fn uniform_2_f(&self, location: Option<&WebGlUniformLocation>, x: f32, y: f32) {
        let _ = (location, x, y);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform3f`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "uniform3f"))]
    pub fn uniform_3_f(&self, location: Option<&WebGlUniformLocation>, x: f32, y: f32, z: f32) {
        let _ = (location, x, y, z);
        match self.absent {}
    }
}

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.uniform4f`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "uniform4f"))]
    pub fn uniform_4_f(
        &self,
        location: Option<&WebGlUniformLocation>,
        x: f32,
        y: f32,
        z: f32,
        w: f32,
    ) {
        let _ = (location, x, y, z, w);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform1i`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "uniform1i"))]
    pub fn uniform_1_i(&self, location: Option<&WebGlUniformLocation>, x: i32) {
        let _ = (location, x);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform2i`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "uniform2i"))]
    pub fn uniform_2_i(&self, location: Option<&WebGlUniformLocation>, x: i32, y: i32) {
        let _ = (location, x, y);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform3i`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "uniform3i"))]
    pub fn uniform_3_i(&self, location: Option<&WebGlUniformLocation>, x: i32, y: i32, z: i32) {
        let _ = (location, x, y, z);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform4i`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "uniform4i"))]
    pub fn uniform_4_i(
        &self,
        location: Option<&WebGlUniformLocation>,
        x: i32,
        y: i32,
        z: i32,
        w: i32,
    ) {
        let _ = (location, x, y, z, w);
        match self.absent {}
    }

    /// `WebGLRenderingContext.useProgram`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "useProgram"))]
    pub fn use_program(&self, program: Option<&WebGlProgram>) {
        let _ = program;
        match self.absent {}
    }

    /// `WebGLRenderingContext.validateProgram`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "validateProgram"))]
    pub fn validate_program(&self, program: &WebGlProgram) {
        let _ = program;
        match self.absent {}
    }

    /// `WebGLRenderingContext.vertexAttrib1f`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "vertexAttrib1f"))]
    pub fn vertex_attrib_1_f(&self, index: u32, x: f32) {
        let _ = (index, x);
        match self.absent {}
    }

    /// `WebGLRenderingContext.vertexAttrib2f`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "vertexAttrib2f"))]
    pub fn vertex_attrib_2_f(&self, index: u32, x: f32, y: f32) {
        let _ = (index, x, y);
        match self.absent {}
    }

    /// `WebGLRenderingContext.vertexAttrib3f`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "vertexAttrib3f"))]
    pub fn vertex_attrib_3_f(&self, index: u32, x: f32, y: f32, z: f32) {
        let _ = (index, x, y, z);
        match self.absent {}
    }
}
