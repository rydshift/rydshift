// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GpuRenderBundleEncoder {
    /// `GPURenderBundleEncoder.draw`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.draw`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "draw"))]
    pub fn draw(&self, vertex_count: u32) {
        let _ = vertex_count;
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.draw`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.draw`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "draw"))]
    pub fn draw_with_instance_count(&self, vertex_count: u32, instance_count: u32) {
        let _ = (vertex_count, instance_count);
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.draw`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.draw`).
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

    /// `GPURenderBundleEncoder.draw`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.draw`).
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

    /// `GPURenderBundleEncoder.drawIndexed`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.drawIndexed`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawIndexed"))]
    pub fn draw_indexed(&self, index_count: u32) {
        let _ = index_count;
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.drawIndexed`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.drawIndexed`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawIndexed"))]
    pub fn draw_indexed_with_instance_count(&self, index_count: u32, instance_count: u32) {
        let _ = (index_count, instance_count);
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.drawIndexed`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.drawIndexed`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawIndexed"))]
    pub fn draw_indexed_with_instance_count_and_first_index(
        &self,
        index_count: u32,
        instance_count: u32,
        first_index: u32,
    ) {
        let _ = (index_count, instance_count, first_index);
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.drawIndexed`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.drawIndexed`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawIndexed"))]
    pub fn draw_indexed_with_instance_count_and_first_index_and_base_vertex(
        &self,
        index_count: u32,
        instance_count: u32,
        first_index: u32,
        base_vertex: i32,
    ) {
        let _ = (index_count, instance_count, first_index, base_vertex);
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.drawIndexed`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.drawIndexed`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawIndexed"))]
    pub fn draw_indexed_with_instance_count_and_first_index_and_base_vertex_and_first_instance(
        &self,
        index_count: u32,
        instance_count: u32,
        first_index: u32,
        base_vertex: i32,
        first_instance: u32,
    ) {
        let _ = (
            index_count,
            instance_count,
            first_index,
            base_vertex,
            first_instance,
        );
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.drawIndirect`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.drawIndirect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawIndirect"))]
    pub fn draw_indirect(&self, indirect_buffer: &GpuBuffer, indirect_offset: u64) {
        let _ = (indirect_buffer, indirect_offset);
        match self.absent {}
    }
}

impl GpuRenderBundleEncoder {
    /// `GPURenderBundleEncoder.drawIndexedIndirect`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.drawIndexedIndirect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawIndexedIndirect"))]
    pub fn draw_indexed_indirect(&self, indirect_buffer: &GpuBuffer, indirect_offset: u64) {
        let _ = (indirect_buffer, indirect_offset);
        match self.absent {}
    }
}

/// `GPUQueue`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUQueue).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUQueue`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUQueue"))]
pub struct GpuQueue {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuQueue {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuQueue {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuQueue {}

impl Handle for GpuQueue {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuQueue {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUQueue"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
