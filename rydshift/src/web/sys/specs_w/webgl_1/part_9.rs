// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.uniform4f`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform4f"))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform1i"))]
    pub fn uniform_1_i(&self, location: Option<&WebGlUniformLocation>, x: i32) {
        let _ = (location, x);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform2i`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform2i"))]
    pub fn uniform_2_i(&self, location: Option<&WebGlUniformLocation>, x: i32, y: i32) {
        let _ = (location, x, y);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform3i`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform3i"))]
    pub fn uniform_3_i(&self, location: Option<&WebGlUniformLocation>, x: i32, y: i32, z: i32) {
        let _ = (location, x, y, z);
        match self.absent {}
    }

    /// `WebGLRenderingContext.uniform4i`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniform4i"))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(method = "useProgram"))]
    pub fn use_program(&self, program: Option<&WebGlProgram>) {
        let _ = program;
        match self.absent {}
    }

    /// `WebGLRenderingContext.validateProgram`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "validateProgram"))]
    pub fn validate_program(&self, program: &WebGlProgram) {
        let _ = program;
        match self.absent {}
    }

    /// `WebGLRenderingContext.vertexAttrib1f`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "vertexAttrib1f"))]
    pub fn vertex_attrib_1_f(&self, index: u32, x: f32) {
        let _ = (index, x);
        match self.absent {}
    }

    /// `WebGLRenderingContext.vertexAttrib2f`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "vertexAttrib2f"))]
    pub fn vertex_attrib_2_f(&self, index: u32, x: f32, y: f32) {
        let _ = (index, x, y);
        match self.absent {}
    }

    /// `WebGLRenderingContext.vertexAttrib3f`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "vertexAttrib3f"))]
    pub fn vertex_attrib_3_f(&self, index: u32, x: f32, y: f32, z: f32) {
        let _ = (index, x, y, z);
        match self.absent {}
    }
}

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.vertexAttrib4f`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "vertexAttrib4f"))]
    pub fn vertex_attrib_4_f(&self, index: u32, x: f32, y: f32, z: f32, w: f32) {
        let _ = (index, x, y, z, w);
        match self.absent {}
    }

    /// `WebGLRenderingContext.vertexAttrib1fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "vertexAttrib1fv"))]
    pub fn vertex_attrib_1_fv(&self, index: u32, values: Float32List) {
        let _ = (index, values);
        match self.absent {}
    }

    /// `WebGLRenderingContext.vertexAttrib2fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "vertexAttrib2fv"))]
    pub fn vertex_attrib_2_fv(&self, index: u32, values: Float32List) {
        let _ = (index, values);
        match self.absent {}
    }

    /// `WebGLRenderingContext.vertexAttrib3fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "vertexAttrib3fv"))]
    pub fn vertex_attrib_3_fv(&self, index: u32, values: Float32List) {
        let _ = (index, values);
        match self.absent {}
    }

    /// `WebGLRenderingContext.vertexAttrib4fv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "vertexAttrib4fv"))]
    pub fn vertex_attrib_4_fv(&self, index: u32, values: Float32List) {
        let _ = (index, values);
        match self.absent {}
    }

    /// `WebGLRenderingContext.vertexAttribPointer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "vertexAttribPointer"))]
    pub fn vertex_attrib_pointer(
        &self,
        index: u32,
        size: i32,
        type_: u32,
        normalized: bool,
        stride: i32,
        offset: i64,
    ) {
        let _ = (index, size, type_, normalized, stride, offset);
        match self.absent {}
    }

    /// `WebGLRenderingContext.viewport`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "viewport"))]
    pub fn viewport(&self, x: i32, y: i32, width: i32, height: i32) {
        let _ = (x, y, width, height);
        match self.absent {}
    }

    /// `WebGLRenderingContext.bufferData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bufferData"))]
    pub fn buffer_data_with_g_lenum_and_g_lsizeiptr_and_g_lenum(
        &self,
        target: u32,
        size: i64,
        usage: u32,
    ) {
        let _ = (target, size, usage);
        match self.absent {}
    }

    /// `WebGLRenderingContext.bufferData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bufferData"))]
    pub fn buffer_data_with_g_lenum_and_allow_shared_buffer_source_and_g_lenum(
        &self,
        target: u32,
        data: Option<&[u8]>,
        usage: u32,
    ) {
        let _ = (target, data, usage);
        match self.absent {}
    }

    /// `WebGLRenderingContext.bufferSubData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bufferSubData"))]
    pub fn buffer_sub_data(&self, target: u32, offset: i64, data: &[u8]) {
        let _ = (target, offset, data);
        match self.absent {}
    }
}
