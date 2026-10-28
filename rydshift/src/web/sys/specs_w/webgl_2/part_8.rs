// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.uniform2uiv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform2uiv"))]
    pub fn uniform_2_uiv_with_src_offset_and_src_length(
        &self,
        location: Option<&WebGlUniformLocation>,
        data: Uint32List,
        src_offset: u64,
        src_length: u32,
    ) {
        let _ = (location, data, src_offset, src_length);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform3uiv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform3uiv"))]
    pub fn uniform_3_uiv(&self, location: Option<&WebGlUniformLocation>, data: Uint32List) {
        let _ = (location, data);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform3uiv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform3uiv"))]
    pub fn uniform_3_uiv_with_src_offset(
        &self,
        location: Option<&WebGlUniformLocation>,
        data: Uint32List,
        src_offset: u64,
    ) {
        let _ = (location, data, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform3uiv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform3uiv"))]
    pub fn uniform_3_uiv_with_src_offset_and_src_length(
        &self,
        location: Option<&WebGlUniformLocation>,
        data: Uint32List,
        src_offset: u64,
        src_length: u32,
    ) {
        let _ = (location, data, src_offset, src_length);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform4uiv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform4uiv"))]
    pub fn uniform_4_uiv(&self, location: Option<&WebGlUniformLocation>, data: Uint32List) {
        let _ = (location, data);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform4uiv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform4uiv"))]
    pub fn uniform_4_uiv_with_src_offset(
        &self,
        location: Option<&WebGlUniformLocation>,
        data: Uint32List,
        src_offset: u64,
    ) {
        let _ = (location, data, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform4uiv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform4uiv"))]
    pub fn uniform_4_uiv_with_src_offset_and_src_length(
        &self,
        location: Option<&WebGlUniformLocation>,
        data: Uint32List,
        src_offset: u64,
        src_length: u32,
    ) {
        let _ = (location, data, src_offset, src_length);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniformMatrix3x2fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix3x2fv"))]
    pub fn uniform_matrix_3_x_2_fv(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        data: Float32List,
    ) {
        let _ = (location, transpose, data);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniformMatrix3x2fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix3x2fv"))]
    pub fn uniform_matrix_3_x_2_fv_with_src_offset(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        data: Float32List,
        src_offset: u64,
    ) {
        let _ = (location, transpose, data, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniformMatrix3x2fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix3x2fv"))]
    pub fn uniform_matrix_3_x_2_fv_with_src_offset_and_src_length(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        data: Float32List,
        src_offset: u64,
        src_length: u32,
    ) {
        let _ = (location, transpose, data, src_offset, src_length);
        match self.absent {}
    }
}
