// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GpuRenderPassEncoder {
    /// `GPURenderPassEncoder.setIndexBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.setIndexBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setIndexBuffer"))]
    pub fn set_index_buffer(&self, buffer: &GpuBuffer, index_format: GpuIndexFormat) {
        let _ = (buffer, index_format);
        match self.absent {}
    }

    /// `GPURenderPassEncoder.setIndexBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.setIndexBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setIndexBuffer"))]
    pub fn set_index_buffer_with_offset(
        &self,
        buffer: &GpuBuffer,
        index_format: GpuIndexFormat,
        offset: u64,
    ) {
        let _ = (buffer, index_format, offset);
        match self.absent {}
    }

    /// `GPURenderPassEncoder.setIndexBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.setIndexBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setIndexBuffer"))]
    pub fn set_index_buffer_with_offset_and_size(
        &self,
        buffer: &GpuBuffer,
        index_format: GpuIndexFormat,
        offset: u64,
        size: u64,
    ) {
        let _ = (buffer, index_format, offset, size);
        match self.absent {}
    }

    /// `GPURenderPassEncoder.setVertexBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.setVertexBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setVertexBuffer"))]
    pub fn set_vertex_buffer(&self, slot: u32, buffer: Option<&GpuBuffer>) {
        let _ = (slot, buffer);
        match self.absent {}
    }

    /// `GPURenderPassEncoder.setVertexBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.setVertexBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setVertexBuffer"))]
    pub fn set_vertex_buffer_with_offset(
        &self,
        slot: u32,
        buffer: Option<&GpuBuffer>,
        offset: u64,
    ) {
        let _ = (slot, buffer, offset);
        match self.absent {}
    }

    /// `GPURenderPassEncoder.setVertexBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.setVertexBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setVertexBuffer"))]
    pub fn set_vertex_buffer_with_offset_and_size(
        &self,
        slot: u32,
        buffer: Option<&GpuBuffer>,
        offset: u64,
        size: u64,
    ) {
        let _ = (slot, buffer, offset, size);
        match self.absent {}
    }

    /// `GPURenderPassEncoder.draw`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.draw`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "draw"))]
    pub fn draw(&self, vertex_count: u32) {
        let _ = vertex_count;
        match self.absent {}
    }

    /// `GPURenderPassEncoder.draw`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.draw`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "draw"))]
    pub fn draw_with_instance_count(&self, vertex_count: u32, instance_count: u32) {
        let _ = (vertex_count, instance_count);
        match self.absent {}
    }

    /// `GPURenderPassEncoder.draw`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.draw`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "draw"))]
    pub fn draw_with_instance_count_and_first_vertex(
        &self,
        vertex_count: u32,
        instance_count: u32,
        first_vertex: u32,
    ) {
        let _ = (vertex_count, instance_count, first_vertex);
        match self.absent {}
    }

    /// `GPURenderPassEncoder.draw`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.draw`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "draw"))]
    pub fn draw_with_instance_count_and_first_vertex_and_first_instance(
        &self,
        vertex_count: u32,
        instance_count: u32,
        first_vertex: u32,
        first_instance: u32,
    ) {
        let _ = (vertex_count, instance_count, first_vertex, first_instance);
        match self.absent {}
    }
}
