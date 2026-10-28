// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GpuRenderPassEncoder {
    /// `GPURenderPassEncoder.drawIndexed`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.drawIndexed`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawIndexed"))]
    pub fn draw_indexed(&self, index_count: u32) {
        let _ = index_count;
        match self.absent {}
    }

    /// `GPURenderPassEncoder.drawIndexed`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.drawIndexed`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawIndexed"))]
    pub fn draw_indexed_with_instance_count(&self, index_count: u32, instance_count: u32) {
        let _ = (index_count, instance_count);
        match self.absent {}
    }

    /// `GPURenderPassEncoder.drawIndexed`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.drawIndexed`).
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

    /// `GPURenderPassEncoder.drawIndexed`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.drawIndexed`).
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

    /// `GPURenderPassEncoder.drawIndexed`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.drawIndexed`).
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

    /// `GPURenderPassEncoder.drawIndirect`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.drawIndirect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawIndirect"))]
    pub fn draw_indirect(&self, indirect_buffer: &GpuBuffer, indirect_offset: u64) {
        let _ = (indirect_buffer, indirect_offset);
        match self.absent {}
    }

    /// `GPURenderPassEncoder.drawIndexedIndirect`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.drawIndexedIndirect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawIndexedIndirect"))]
    pub fn draw_indexed_indirect(&self, indirect_buffer: &GpuBuffer, indirect_offset: u64) {
        let _ = (indirect_buffer, indirect_offset);
        match self.absent {}
    }
}

/// `GPURenderBundle`: [MDN](https://developer.mozilla.org/docs/Web/API/GPURenderBundle).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundle`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPURenderBundle"))]
pub struct GpuRenderBundle {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuRenderBundle {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuRenderBundle {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuRenderBundle {}

impl Handle for GpuRenderBundle {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuRenderBundle {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPURenderBundle"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuRenderBundle {
    /// `GPURenderBundle.label`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundle.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `GPURenderBundle.label`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundle.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `GPURenderBundleEncoder`: [MDN](https://developer.mozilla.org/docs/Web/API/GPURenderBundleEncoder).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPURenderBundleEncoder"))]
pub struct GpuRenderBundleEncoder {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuRenderBundleEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuRenderBundleEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuRenderBundleEncoder {}

impl Handle for GpuRenderBundleEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuRenderBundleEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPURenderBundleEncoder"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
