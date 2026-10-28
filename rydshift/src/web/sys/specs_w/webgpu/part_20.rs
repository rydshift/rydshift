// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GpuRenderPassEncoder {
    /// `GPURenderPassEncoder.pushDebugGroup`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.pushDebugGroup`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "pushDebugGroup"))]
    pub fn push_debug_group(&self, group_label: &str) {
        let _ = group_label;
        match self.absent {}
    }

    /// `GPURenderPassEncoder.popDebugGroup`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.popDebugGroup`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "popDebugGroup"))]
    pub fn pop_debug_group(&self) {
        match self.absent {}
    }

    /// `GPURenderPassEncoder.insertDebugMarker`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.insertDebugMarker`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertDebugMarker"))]
    pub fn insert_debug_marker(&self, marker_label: &str) {
        let _ = marker_label;
        match self.absent {}
    }

    /// `GPURenderPassEncoder.setBindGroup`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.setBindGroup`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setBindGroup", throws))]
    pub fn set_bind_group_with_gpu_index_32_and_gpu_bind_group(
        &self,
        index: u32,
        bind_group: Option<&GpuBindGroup>,
    ) -> Result<(), JsError> {
        let _ = (index, bind_group);
        match self.absent {}
    }

    /// `GPURenderPassEncoder.setBindGroup`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.setBindGroup`).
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

    /// `GPURenderPassEncoder.setBindGroup`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.setBindGroup`).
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

    /// `GPURenderPassEncoder.setImmediates`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.GPURenderPassEncoder.setImmediates`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setImmediates", throws))]
    pub fn set_immediates(
        &self,
        feature: crate::web::sys::features::GpuRenderPassEncoderSetImmediates,
        range_offset: u32,
        data: &[u8],
    ) -> Result<(), JsError> {
        let _ = (feature, range_offset, data);
        match self.absent {}
    }

    /// `GPURenderPassEncoder.setImmediates`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.GPURenderPassEncoder.setImmediates`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setImmediates", throws))]
    pub fn set_immediates_with_data_offset(
        &self,
        feature: crate::web::sys::features::GpuRenderPassEncoderSetImmediates,
        range_offset: u32,
        data: &[u8],
        data_offset: u64,
    ) -> Result<(), JsError> {
        let _ = (feature, range_offset, data, data_offset);
        match self.absent {}
    }

    /// `GPURenderPassEncoder.setImmediates`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.GPURenderPassEncoder.setImmediates`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setImmediates", throws))]
    pub fn set_immediates_with_data_offset_and_data_size(
        &self,
        feature: crate::web::sys::features::GpuRenderPassEncoderSetImmediates,
        range_offset: u32,
        data: &[u8],
        data_offset: u64,
        data_size: u64,
    ) -> Result<(), JsError> {
        let _ = (feature, range_offset, data, data_offset, data_size);
        match self.absent {}
    }

    /// `GPURenderPassEncoder.setPipeline`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.setPipeline`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setPipeline"))]
    pub fn set_pipeline(&self, pipeline: &GpuRenderPipeline) {
        let _ = pipeline;
        match self.absent {}
    }
}
