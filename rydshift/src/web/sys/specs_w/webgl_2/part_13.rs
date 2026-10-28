// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.pauseTransformFeedback`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "pauseTransformFeedback"))]
    pub fn pause_transform_feedback(&self) {
        match self.absent {}
    }

    /// `WebGL2RenderingContext.resumeTransformFeedback`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "resumeTransformFeedback"))]
    pub fn resume_transform_feedback(&self) {
        match self.absent {}
    }

    /// `WebGL2RenderingContext.bindBufferBase`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bindBufferBase"))]
    pub fn bind_buffer_base(&self, target: u32, index: u32, buffer: Option<&WebGlBuffer>) {
        let _ = (target, index, buffer);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.bindBufferRange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bindBufferRange"))]
    pub fn bind_buffer_range(
        &self,
        target: u32,
        index: u32,
        buffer: Option<&WebGlBuffer>,
        offset: i64,
        size: i64,
    ) {
        let _ = (target, index, buffer, offset, size);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getIndexedParameter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getIndexedParameter", throws))]
    pub fn get_indexed_parameter(&self, target: u32, index: u32) -> Result<JsValue, JsError> {
        let _ = (target, index);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getUniformIndices`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getUniformIndices"))]
    pub fn get_uniform_indices(
        &self,
        program: &WebGlProgram,
        uniform_names: &[&str],
    ) -> Option<Vec<u32>> {
        let _ = (program, uniform_names);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getActiveUniforms`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getActiveUniforms"))]
    pub fn get_active_uniforms(
        &self,
        program: &WebGlProgram,
        uniform_indices: &[u32],
        pname: u32,
    ) -> JsValue {
        let _ = (program, uniform_indices, pname);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getUniformBlockIndex`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getUniformBlockIndex"))]
    pub fn get_uniform_block_index(&self, program: &WebGlProgram, uniform_block_name: &str) -> u32 {
        let _ = (program, uniform_block_name);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getActiveUniformBlockParameter`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getActiveUniformBlockParameter", throws)
    )]
    pub fn get_active_uniform_block_parameter(
        &self,
        program: &WebGlProgram,
        uniform_block_index: u32,
        pname: u32,
    ) -> Result<JsValue, JsError> {
        let _ = (program, uniform_block_index, pname);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getActiveUniformBlockName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getActiveUniformBlockName"))]
    pub fn get_active_uniform_block_name(
        &self,
        program: &WebGlProgram,
        uniform_block_index: u32,
    ) -> Option<String> {
        let _ = (program, uniform_block_index);
        match self.absent {}
    }
}

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.uniformBlockBinding`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "uniformBlockBinding"))]
    pub fn uniform_block_binding(
        &self,
        program: &WebGlProgram,
        uniform_block_index: u32,
        uniform_block_binding: u32,
    ) {
        let _ = (program, uniform_block_index, uniform_block_binding);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.createVertexArray`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createVertexArray"))]
    pub fn create_vertex_array(&self) -> WebGlVertexArrayObject {
        match self.absent {}
    }

    /// `WebGL2RenderingContext.deleteVertexArray`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteVertexArray"))]
    pub fn delete_vertex_array(&self, vertex_array: Option<&WebGlVertexArrayObject>) {
        let _ = vertex_array;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.isVertexArray`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isVertexArray"))]
    pub fn is_vertex_array(&self, vertex_array: Option<&WebGlVertexArrayObject>) -> bool {
        let _ = vertex_array;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.bindVertexArray`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bindVertexArray"))]
    pub fn bind_vertex_array(&self, array: Option<&WebGlVertexArrayObject>) {
        let _ = array;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.bufferData`.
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

    /// `WebGL2RenderingContext.bufferData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bufferData"))]
    pub fn buffer_data_with_g_lenum_and_allow_shared_buffer_source_and_g_lenum(
        &self,
        target: u32,
        src_data: Option<&[u8]>,
        usage: u32,
    ) {
        let _ = (target, src_data, usage);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.bufferSubData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bufferSubData"))]
    pub fn buffer_sub_data_with_g_lenum_and_g_lintptr_and_allow_shared_buffer_source(
        &self,
        target: u32,
        dst_byte_offset: i64,
        src_data: &[u8],
    ) {
        let _ = (target, dst_byte_offset, src_data);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.bufferData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bufferData"))]
    pub fn buffer_data_with_g_lenum_and_array_buffer_view_and_g_lenum_and_unsigned_long_long(
        &self,
        target: u32,
        src_data: &[u8],
        usage: u32,
        src_offset: u64,
    ) {
        let _ = (target, src_data, usage, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.bufferData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bufferData"))]
    pub fn buffer_data_with_g_lenum_and_array_buffer_view_and_g_lenum_and_unsigned_long_long_and_g_luint(
        &self,
        target: u32,
        src_data: &[u8],
        usage: u32,
        src_offset: u64,
        length: u32,
    ) {
        let _ = (target, src_data, usage, src_offset, length);
        match self.absent {}
    }
}
