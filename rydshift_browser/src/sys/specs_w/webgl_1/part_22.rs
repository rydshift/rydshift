// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.uniform4fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "uniform4fv"))]
    pub fn uniform_4_fv(&self, location: Option<&WebGlUniformLocation>, v: Float32List) {
        let _ = (location, v);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform1iv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "uniform1iv"))]
    pub fn uniform_1_iv(&self, location: Option<&WebGlUniformLocation>, v: Int32List) {
        let _ = (location, v);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform2iv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "uniform2iv"))]
    pub fn uniform_2_iv(&self, location: Option<&WebGlUniformLocation>, v: Int32List) {
        let _ = (location, v);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform3iv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "uniform3iv"))]
    pub fn uniform_3_iv(&self, location: Option<&WebGlUniformLocation>, v: Int32List) {
        let _ = (location, v);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform4iv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "uniform4iv"))]
    pub fn uniform_4_iv(&self, location: Option<&WebGlUniformLocation>, v: Int32List) {
        let _ = (location, v);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniformMatrix2fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "uniformMatrix2fv"))]
    pub fn uniform_matrix_2_fv(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        value: Float32List,
    ) {
        let _ = (location, transpose, value);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniformMatrix3fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "uniformMatrix3fv"))]
    pub fn uniform_matrix_3_fv(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        value: Float32List,
    ) {
        let _ = (location, transpose, value);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniformMatrix4fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "uniformMatrix4fv"))]
    pub fn uniform_matrix_4_fv(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        value: Float32List,
    ) {
        let _ = (location, transpose, value);
        match self.absent {}
    }
}
