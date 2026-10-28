// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.uniform4fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform4fv"))]
    pub fn uniform_4_fv_with_src_offset(
        &self,
        location: Option<&WebGlUniformLocation>,
        data: Float32List,
        src_offset: u64,
    ) {
        let _ = (location, data, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform4fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform4fv"))]
    pub fn uniform_4_fv_with_src_offset_and_src_length(
        &self,
        location: Option<&WebGlUniformLocation>,
        data: Float32List,
        src_offset: u64,
        src_length: u32,
    ) {
        let _ = (location, data, src_offset, src_length);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform1iv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform1iv"))]
    pub fn uniform_1_iv(&self, location: Option<&WebGlUniformLocation>, data: Int32List) {
        let _ = (location, data);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform1iv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform1iv"))]
    pub fn uniform_1_iv_with_src_offset(
        &self,
        location: Option<&WebGlUniformLocation>,
        data: Int32List,
        src_offset: u64,
    ) {
        let _ = (location, data, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform1iv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform1iv"))]
    pub fn uniform_1_iv_with_src_offset_and_src_length(
        &self,
        location: Option<&WebGlUniformLocation>,
        data: Int32List,
        src_offset: u64,
        src_length: u32,
    ) {
        let _ = (location, data, src_offset, src_length);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform2iv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform2iv"))]
    pub fn uniform_2_iv(&self, location: Option<&WebGlUniformLocation>, data: Int32List) {
        let _ = (location, data);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform2iv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform2iv"))]
    pub fn uniform_2_iv_with_src_offset(
        &self,
        location: Option<&WebGlUniformLocation>,
        data: Int32List,
        src_offset: u64,
    ) {
        let _ = (location, data, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform2iv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform2iv"))]
    pub fn uniform_2_iv_with_src_offset_and_src_length(
        &self,
        location: Option<&WebGlUniformLocation>,
        data: Int32List,
        src_offset: u64,
        src_length: u32,
    ) {
        let _ = (location, data, src_offset, src_length);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform3iv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform3iv"))]
    pub fn uniform_3_iv(&self, location: Option<&WebGlUniformLocation>, data: Int32List) {
        let _ = (location, data);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.uniform3iv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform3iv"))]
    pub fn uniform_3_iv_with_src_offset(
        &self,
        location: Option<&WebGlUniformLocation>,
        data: Int32List,
        src_offset: u64,
    ) {
        let _ = (location, data, src_offset);
        match self.absent {}
    }
}
