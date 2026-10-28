// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.uniformMatrix2x4fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix2x4fv"))]
    pub fn uniform_matrix_2_x_4_fv_with_src_offset(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        data: Float32List,
        src_offset: u64,
    ) {
        let _ = (location, transpose, data, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniformMatrix2x4fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix2x4fv"))]
    pub fn uniform_matrix_2_x_4_fv_with_src_offset_and_src_length(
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

    /// `WebGL2RenderingContext.uniformMatrix3x4fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix3x4fv"))]
    pub fn uniform_matrix_3_x_4_fv(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        data: Float32List,
    ) {
        let _ = (location, transpose, data);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniformMatrix3x4fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix3x4fv"))]
    pub fn uniform_matrix_3_x_4_fv_with_src_offset(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        data: Float32List,
        src_offset: u64,
    ) {
        let _ = (location, transpose, data, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniformMatrix3x4fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix3x4fv"))]
    pub fn uniform_matrix_3_x_4_fv_with_src_offset_and_src_length(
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

    /// `WebGL2RenderingContext.vertexAttribI4i`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "vertexAttribI4i"))]
    pub fn vertex_attrib_i_4_i(&self, index: u32, x: i32, y: i32, z: i32, w: i32) {
        let _ = (index, x, y, z, w);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.vertexAttribI4iv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "vertexAttribI4iv"))]
    pub fn vertex_attrib_i_4_iv(&self, index: u32, values: Int32List) {
        let _ = (index, values);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.vertexAttribI4ui`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "vertexAttribI4ui"))]
    pub fn vertex_attrib_i_4_ui(&self, index: u32, x: u32, y: u32, z: u32, w: u32) {
        let _ = (index, x, y, z, w);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.vertexAttribI4uiv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "vertexAttribI4uiv"))]
    pub fn vertex_attrib_i_4_uiv(&self, index: u32, values: Uint32List) {
        let _ = (index, values);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.vertexAttribIPointer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "vertexAttribIPointer"))]
    pub fn vertex_attrib_i_pointer(
        &self,
        index: u32,
        size: i32,
        type_: u32,
        stride: i32,
        offset: i64,
    ) {
        let _ = (index, size, type_, stride, offset);
        match self.absent {}
    }
}
