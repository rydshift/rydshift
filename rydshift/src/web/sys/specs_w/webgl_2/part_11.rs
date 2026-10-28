// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.vertexAttribDivisor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "vertexAttribDivisor"))]
    pub fn vertex_attrib_divisor(&self, index: u32, divisor: u32) {
        let _ = (index, divisor);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.drawArraysInstanced`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawArraysInstanced"))]
    pub fn draw_arrays_instanced(&self, mode: u32, first: i32, count: i32, instance_count: i32) {
        let _ = (mode, first, count, instance_count);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.drawElementsInstanced`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawElementsInstanced"))]
    pub fn draw_elements_instanced(
        &self,
        mode: u32,
        count: i32,
        type_: u32,
        offset: i64,
        instance_count: i32,
    ) {
        let _ = (mode, count, type_, offset, instance_count);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.drawRangeElements`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawRangeElements"))]
    pub fn draw_range_elements(
        &self,
        mode: u32,
        start: u32,
        end: u32,
        count: i32,
        type_: u32,
        offset: i64,
    ) {
        let _ = (mode, start, end, count, type_, offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.drawBuffers`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawBuffers"))]
    pub fn draw_buffers(&self, buffers: &[u32]) {
        let _ = buffers;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.clearBufferfv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearBufferfv"))]
    pub fn clear_bufferfv(&self, buffer: u32, drawbuffer: i32, values: Float32List) {
        let _ = (buffer, drawbuffer, values);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.clearBufferfv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearBufferfv"))]
    pub fn clear_bufferfv_with_src_offset(
        &self,
        buffer: u32,
        drawbuffer: i32,
        values: Float32List,
        src_offset: u64,
    ) {
        let _ = (buffer, drawbuffer, values, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.clearBufferiv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearBufferiv"))]
    pub fn clear_bufferiv(&self, buffer: u32, drawbuffer: i32, values: Int32List) {
        let _ = (buffer, drawbuffer, values);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.clearBufferiv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearBufferiv"))]
    pub fn clear_bufferiv_with_src_offset(
        &self,
        buffer: u32,
        drawbuffer: i32,
        values: Int32List,
        src_offset: u64,
    ) {
        let _ = (buffer, drawbuffer, values, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.clearBufferuiv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearBufferuiv"))]
    pub fn clear_bufferuiv(&self, buffer: u32, drawbuffer: i32, values: Uint32List) {
        let _ = (buffer, drawbuffer, values);
        match self.absent {}
    }
}

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.clearBufferuiv`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearBufferuiv"))]
    pub fn clear_bufferuiv_with_src_offset(
        &self,
        buffer: u32,
        drawbuffer: i32,
        values: Uint32List,
        src_offset: u64,
    ) {
        let _ = (buffer, drawbuffer, values, src_offset);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.clearBufferfi`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearBufferfi"))]
    pub fn clear_bufferfi(&self, buffer: u32, drawbuffer: i32, depth: f32, stencil: i32) {
        let _ = (buffer, drawbuffer, depth, stencil);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.createQuery`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createQuery"))]
    pub fn create_query(&self) -> WebGlQuery {
        match self.absent {}
    }

    /// `WebGL2RenderingContext.deleteQuery`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteQuery"))]
    pub fn delete_query(&self, query: Option<&WebGlQuery>) {
        let _ = query;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.isQuery`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isQuery"))]
    pub fn is_query(&self, query: Option<&WebGlQuery>) -> bool {
        let _ = query;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.beginQuery`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "beginQuery"))]
    pub fn begin_query(&self, target: u32, query: &WebGlQuery) {
        let _ = (target, query);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.endQuery`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "endQuery"))]
    pub fn end_query(&self, target: u32) {
        let _ = target;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getQuery`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getQuery"))]
    pub fn get_query(&self, target: u32, pname: u32) -> Option<WebGlQuery> {
        let _ = (target, pname);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getQueryParameter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getQueryParameter"))]
    pub fn get_query_parameter(&self, query: &WebGlQuery, pname: u32) -> JsValue {
        let _ = (query, pname);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.createSampler`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createSampler"))]
    pub fn create_sampler(&self) -> WebGlSampler {
        match self.absent {}
    }
}
