// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.isTexture`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isTexture"))]
    pub fn is_texture(&self, texture: Option<&WebGlTexture>) -> bool {
        let _ = texture;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.lineWidth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "lineWidth"))]
    pub fn line_width(&self, width: f32) {
        let _ = width;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.linkProgram`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "linkProgram"))]
    pub fn link_program(&self, program: &WebGlProgram) {
        let _ = program;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.pixelStorei`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "pixelStorei"))]
    pub fn pixel_storei(&self, pname: u32, param: i32) {
        let _ = (pname, param);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.polygonOffset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "polygonOffset"))]
    pub fn polygon_offset(&self, factor: f32, units: f32) {
        let _ = (factor, units);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.renderbufferStorage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "renderbufferStorage"))]
    pub fn renderbuffer_storage(&self, target: u32, internalformat: u32, width: i32, height: i32) {
        let _ = (target, internalformat, width, height);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.sampleCoverage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "sampleCoverage"))]
    pub fn sample_coverage(&self, value: f32, invert: bool) {
        let _ = (value, invert);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.scissor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scissor"))]
    pub fn scissor(&self, x: i32, y: i32, width: i32, height: i32) {
        let _ = (x, y, width, height);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.shaderSource`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "shaderSource"))]
    pub fn shader_source(&self, shader: &WebGlShader, source: &str) {
        let _ = (shader, source);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.stencilFunc`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stencilFunc"))]
    pub fn stencil_func(&self, func: u32, ref_: i32, mask: u32) {
        let _ = (func, ref_, mask);
        match self.absent {}
    }
}

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.stencilFuncSeparate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stencilFuncSeparate"))]
    pub fn stencil_func_separate(&self, face: u32, func: u32, ref_: i32, mask: u32) {
        let _ = (face, func, ref_, mask);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.stencilMask`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stencilMask"))]
    pub fn stencil_mask(&self, mask: u32) {
        let _ = mask;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.stencilMaskSeparate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stencilMaskSeparate"))]
    pub fn stencil_mask_separate(&self, face: u32, mask: u32) {
        let _ = (face, mask);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.stencilOp`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stencilOp"))]
    pub fn stencil_op(&self, fail: u32, zfail: u32, zpass: u32) {
        let _ = (fail, zfail, zpass);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.stencilOpSeparate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stencilOpSeparate"))]
    pub fn stencil_op_separate(&self, face: u32, fail: u32, zfail: u32, zpass: u32) {
        let _ = (face, fail, zfail, zpass);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.texParameterf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texParameterf"))]
    pub fn tex_parameterf(&self, target: u32, pname: u32, param: f32) {
        let _ = (target, pname, param);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.texParameteri`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "texParameteri"))]
    pub fn tex_parameteri(&self, target: u32, pname: u32, param: i32) {
        let _ = (target, pname, param);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform1f`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform1f"))]
    pub fn uniform_1_f(&self, location: Option<&WebGlUniformLocation>, x: f32) {
        let _ = (location, x);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform2f`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform2f"))]
    pub fn uniform_2_f(&self, location: Option<&WebGlUniformLocation>, x: f32, y: f32) {
        let _ = (location, x, y);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform3f`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform3f"))]
    pub fn uniform_3_f(&self, location: Option<&WebGlUniformLocation>, x: f32, y: f32, z: f32) {
        let _ = (location, x, y, z);
        match self.absent {}
    }
}
