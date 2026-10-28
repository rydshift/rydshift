// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.uniformMatrix4x2fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix4x2fv"))]
    pub fn uniform_matrix_4_x_2_fv(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        data: Float32List,
    ) {
        let _ = (location, transpose, data);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniformMatrix4x2fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix4x2fv"))]
    pub fn uniform_matrix_4_x_2_fv_with_src_offset(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        data: Float32List,
        src_offset: u64,
    ) {
        let _ = (location, transpose, data, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniformMatrix4x2fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix4x2fv"))]
    pub fn uniform_matrix_4_x_2_fv_with_src_offset_and_src_length(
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

    /// `WebGL2RenderingContext.uniformMatrix2x3fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix2x3fv"))]
    pub fn uniform_matrix_2_x_3_fv(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        data: Float32List,
    ) {
        let _ = (location, transpose, data);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniformMatrix2x3fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix2x3fv"))]
    pub fn uniform_matrix_2_x_3_fv_with_src_offset(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        data: Float32List,
        src_offset: u64,
    ) {
        let _ = (location, transpose, data, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniformMatrix2x3fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix2x3fv"))]
    pub fn uniform_matrix_2_x_3_fv_with_src_offset_and_src_length(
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

    /// `WebGL2RenderingContext.uniformMatrix4x3fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix4x3fv"))]
    pub fn uniform_matrix_4_x_3_fv(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        data: Float32List,
    ) {
        let _ = (location, transpose, data);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniformMatrix4x3fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix4x3fv"))]
    pub fn uniform_matrix_4_x_3_fv_with_src_offset(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        data: Float32List,
        src_offset: u64,
    ) {
        let _ = (location, transpose, data, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniformMatrix4x3fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix4x3fv"))]
    pub fn uniform_matrix_4_x_3_fv_with_src_offset_and_src_length(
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

    /// `WebGL2RenderingContext.uniformMatrix2x4fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix2x4fv"))]
    pub fn uniform_matrix_2_x_4_fv(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        data: Float32List,
    ) {
        let _ = (location, transpose, data);
        match self.absent {}
    }
}
