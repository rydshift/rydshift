// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GpuCommandEncoder {
    /// `GPUCommandEncoder.clearBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder.clearBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearBuffer"))]
    pub fn clear_buffer(&self, buffer: &GpuBuffer) {
        let _ = buffer;
        match self.absent {}
    }

    /// `GPUCommandEncoder.clearBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder.clearBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearBuffer"))]
    pub fn clear_buffer_with_offset(&self, buffer: &GpuBuffer, offset: u64) {
        let _ = (buffer, offset);
        match self.absent {}
    }

    /// `GPUCommandEncoder.clearBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder.clearBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearBuffer"))]
    pub fn clear_buffer_with_offset_and_size(&self, buffer: &GpuBuffer, offset: u64, size: u64) {
        let _ = (buffer, offset, size);
        match self.absent {}
    }

    /// `GPUCommandEncoder.resolveQuerySet`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder.resolveQuerySet`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "resolveQuerySet"))]
    pub fn resolve_query_set(
        &self,
        query_set: &GpuQuerySet,
        first_query: u32,
        query_count: u32,
        destination: &GpuBuffer,
        destination_offset: u64,
    ) {
        let _ = (
            query_set,
            first_query,
            query_count,
            destination,
            destination_offset,
        );
        match self.absent {}
    }

    /// `GPUCommandEncoder.finish`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder.finish`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "finish"))]
    pub fn finish(&self) -> GpuCommandBuffer {
        match self.absent {}
    }

    /// `GPUCommandEncoder.finish`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder.finish`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "finish"))]
    pub fn finish_with_descriptor(
        &self,
        descriptor: &GpuCommandBufferDescriptor,
    ) -> GpuCommandBuffer {
        let _ = descriptor;
        match self.absent {}
    }

    /// `GPUCommandEncoder.label`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `GPUCommandEncoder.label`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `GPUCommandEncoder.pushDebugGroup`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder.pushDebugGroup`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "pushDebugGroup"))]
    pub fn push_debug_group(&self, group_label: &str) {
        let _ = group_label;
        match self.absent {}
    }

    /// `GPUCommandEncoder.popDebugGroup`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder.popDebugGroup`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "popDebugGroup"))]
    pub fn pop_debug_group(&self) {
        match self.absent {}
    }
}

impl GpuCommandEncoder {
    /// `GPUCommandEncoder.insertDebugMarker`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder.insertDebugMarker`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertDebugMarker"))]
    pub fn insert_debug_marker(&self, marker_label: &str) {
        let _ = marker_label;
        match self.absent {}
    }
}

/// `GPUComputePassEncoder`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUComputePassEncoder).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePassEncoder`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUComputePassEncoder"))]
pub struct GpuComputePassEncoder {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuComputePassEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuComputePassEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuComputePassEncoder {}

impl Handle for GpuComputePassEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuComputePassEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUComputePassEncoder"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
