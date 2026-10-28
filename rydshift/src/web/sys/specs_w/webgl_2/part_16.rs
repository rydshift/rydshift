// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.uniform1fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform1fv"))]
    pub fn uniform_1_fv(&self, location: Option<&WebGlUniformLocation>, data: Float32List) {
        let _ = (location, data);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform1fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform1fv"))]
    pub fn uniform_1_fv_with_src_offset(
        &self,
        location: Option<&WebGlUniformLocation>,
        data: Float32List,
        src_offset: u64,
    ) {
        let _ = (location, data, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform1fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform1fv"))]
    pub fn uniform_1_fv_with_src_offset_and_src_length(
        &self,
        location: Option<&WebGlUniformLocation>,
        data: Float32List,
        src_offset: u64,
        src_length: u32,
    ) {
        let _ = (location, data, src_offset, src_length);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform2fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform2fv"))]
    pub fn uniform_2_fv(&self, location: Option<&WebGlUniformLocation>, data: Float32List) {
        let _ = (location, data);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform2fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform2fv"))]
    pub fn uniform_2_fv_with_src_offset(
        &self,
        location: Option<&WebGlUniformLocation>,
        data: Float32List,
        src_offset: u64,
    ) {
        let _ = (location, data, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform2fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform2fv"))]
    pub fn uniform_2_fv_with_src_offset_and_src_length(
        &self,
        location: Option<&WebGlUniformLocation>,
        data: Float32List,
        src_offset: u64,
        src_length: u32,
    ) {
        let _ = (location, data, src_offset, src_length);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform3fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform3fv"))]
    pub fn uniform_3_fv(&self, location: Option<&WebGlUniformLocation>, data: Float32List) {
        let _ = (location, data);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform3fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform3fv"))]
    pub fn uniform_3_fv_with_src_offset(
        &self,
        location: Option<&WebGlUniformLocation>,
        data: Float32List,
        src_offset: u64,
    ) {
        let _ = (location, data, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform3fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform3fv"))]
    pub fn uniform_3_fv_with_src_offset_and_src_length(
        &self,
        location: Option<&WebGlUniformLocation>,
        data: Float32List,
        src_offset: u64,
        src_length: u32,
    ) {
        let _ = (location, data, src_offset, src_length);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform4fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform4fv"))]
    pub fn uniform_4_fv(&self, location: Option<&WebGlUniformLocation>, data: Float32List) {
        let _ = (location, data);
        match self.absent {}
    }
}
