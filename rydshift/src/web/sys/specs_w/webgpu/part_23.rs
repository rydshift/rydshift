// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GpuRenderBundleEncoder {
    /// `GPURenderBundleEncoder.finish`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.finish`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "finish"))]
    pub fn finish(&self) -> GpuRenderBundle {
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.finish`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.finish`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "finish"))]
    pub fn finish_with_descriptor(
        &self,
        descriptor: &GpuRenderBundleDescriptor,
    ) -> GpuRenderBundle {
        let _ = descriptor;
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.label`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.label`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.pushDebugGroup`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.pushDebugGroup`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "pushDebugGroup"))]
    pub fn push_debug_group(&self, group_label: &str) {
        let _ = group_label;
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.popDebugGroup`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.popDebugGroup`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "popDebugGroup"))]
    pub fn pop_debug_group(&self) {
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.insertDebugMarker`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.insertDebugMarker`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertDebugMarker"))]
    pub fn insert_debug_marker(&self, marker_label: &str) {
        let _ = marker_label;
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.setBindGroup`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.setBindGroup`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setBindGroup", throws))]
    pub fn set_bind_group_with_gpu_index_32_and_gpu_bind_group(
        &self,
        index: u32,
        bind_group: Option<&GpuBindGroup>,
    ) -> Result<(), JsError> {
        let _ = (index, bind_group);
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.setBindGroup`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.setBindGroup`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setBindGroup", throws))]
    pub fn set_bind_group_with_gpu_index_32_and_gpu_bind_group_and_gpu_buffer_dynamic_offset_sequence(
        &self,
        index: u32,
        bind_group: Option<&GpuBindGroup>,
        dynamic_offsets: &[u32],
    ) -> Result<(), JsError> {
        let _ = (index, bind_group, dynamic_offsets);
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.setBindGroup`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.setBindGroup`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setBindGroup", throws))]
    pub fn set_bind_group_with_gpu_index_32_and_gpu_bind_group_and_uint_32_array_and_gpu_size_64_and_gpu_size_32(
        &self,
        index: u32,
        bind_group: Option<&GpuBindGroup>,
        dynamic_offsets_data: &JsValue,
        dynamic_offsets_data_start: u64,
        dynamic_offsets_data_length: u32,
    ) -> Result<(), JsError> {
        let _ = (
            index,
            bind_group,
            dynamic_offsets_data,
            dynamic_offsets_data_start,
            dynamic_offsets_data_length,
        );
        match self.absent {}
    }
}
