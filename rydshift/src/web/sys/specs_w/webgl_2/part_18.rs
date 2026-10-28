// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.uniform3iv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform3iv"))]
    pub fn uniform_3_iv_with_src_offset_and_src_length(
        &self,
        location: Option<&WebGlUniformLocation>,
        data: Int32List,
        src_offset: u64,
        src_length: u32,
    ) {
        let _ = (location, data, src_offset, src_length);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform4iv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform4iv"))]
    pub fn uniform_4_iv(&self, location: Option<&WebGlUniformLocation>, data: Int32List) {
        let _ = (location, data);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform4iv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform4iv"))]
    pub fn uniform_4_iv_with_src_offset(
        &self,
        location: Option<&WebGlUniformLocation>,
        data: Int32List,
        src_offset: u64,
    ) {
        let _ = (location, data, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform4iv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform4iv"))]
    pub fn uniform_4_iv_with_src_offset_and_src_length(
        &self,
        location: Option<&WebGlUniformLocation>,
        data: Int32List,
        src_offset: u64,
        src_length: u32,
    ) {
        let _ = (location, data, src_offset, src_length);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniformMatrix2fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix2fv"))]
    pub fn uniform_matrix_2_fv(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        data: Float32List,
    ) {
        let _ = (location, transpose, data);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniformMatrix2fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix2fv"))]
    pub fn uniform_matrix_2_fv_with_src_offset(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        data: Float32List,
        src_offset: u64,
    ) {
        let _ = (location, transpose, data, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniformMatrix2fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix2fv"))]
    pub fn uniform_matrix_2_fv_with_src_offset_and_src_length(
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

    /// `WebGL2RenderingContext.uniformMatrix3fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix3fv"))]
    pub fn uniform_matrix_3_fv(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        data: Float32List,
    ) {
        let _ = (location, transpose, data);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniformMatrix3fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix3fv"))]
    pub fn uniform_matrix_3_fv_with_src_offset(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        data: Float32List,
        src_offset: u64,
    ) {
        let _ = (location, transpose, data, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniformMatrix3fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix3fv"))]
    pub fn uniform_matrix_3_fv_with_src_offset_and_src_length(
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

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.uniformMatrix4fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix4fv"))]
    pub fn uniform_matrix_4_fv(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        data: Float32List,
    ) {
        let _ = (location, transpose, data);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniformMatrix4fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix4fv"))]
    pub fn uniform_matrix_4_fv_with_src_offset(
        &self,
        location: Option<&WebGlUniformLocation>,
        transpose: bool,
        data: Float32List,
        src_offset: u64,
    ) {
        let _ = (location, transpose, data, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniformMatrix4fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformMatrix4fv"))]
    pub fn uniform_matrix_4_fv_with_src_offset_and_src_length(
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

    /// `WebGL2RenderingContext.readPixels`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "readPixels", throws))]
    pub fn read_pixels_with_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lenum_and_array_buffer_view(
        &self,
        arguments: WebGl2RenderingContextReadPixelsDstDataArguments<'_>,
    ) -> Result<(), JsError> {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.readPixels`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "readPixels", throws))]
    pub fn read_pixels_with_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lenum_and_g_lintptr(
        &self,
        arguments: WebGl2RenderingContextReadPixelsOffsetArguments,
    ) -> Result<(), JsError> {
        let _ = arguments;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.readPixels`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "readPixels", throws))]
    pub fn read_pixels_with_g_lint_and_g_lint_and_g_lsizei_and_g_lsizei_and_g_lenum_and_g_lenum_and_array_buffer_view_and_unsigned_long_long(
        &self,
        arguments: WebGl2RenderingContextReadPixelsDstDataDstOffsetArguments<'_>,
    ) -> Result<(), JsError> {
        let _ = arguments;
        match self.absent {}
    }
}
