// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GpuComputePassEncoder {
    /// `GPUComputePassEncoder.insertDebugMarker`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePassEncoder.insertDebugMarker`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "insertDebugMarker"))]
    pub fn insert_debug_marker(&self, marker_label: &str) {
        let _ = marker_label;
        match self.absent {}
    }

    /// `GPUComputePassEncoder.setBindGroup`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePassEncoder.setBindGroup`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setBindGroup", throws))]
    pub fn set_bind_group_with_gpu_index_32_and_gpu_bind_group(
        &self,
        index: u32,
        bind_group: Option<&GpuBindGroup>,
    ) -> Result<(), JsError> {
        let _ = (index, bind_group);
        match self.absent {}
    }

    /// `GPUComputePassEncoder.setBindGroup`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePassEncoder.setBindGroup`).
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

    /// `GPUComputePassEncoder.setBindGroup`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePassEncoder.setBindGroup`).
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

    /// `GPUComputePassEncoder.setImmediates`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.GPUComputePassEncoder.setImmediates`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setImmediates", throws))]
    pub fn set_immediates(
        &self,
        feature: crate::web::sys::features::GpuComputePassEncoderSetImmediates,
        range_offset: u32,
        data: &[u8],
    ) -> Result<(), JsError> {
        let _ = (feature, range_offset, data);
        match self.absent {}
    }

    /// `GPUComputePassEncoder.setImmediates`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.GPUComputePassEncoder.setImmediates`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setImmediates", throws))]
    pub fn set_immediates_with_data_offset(
        &self,
        feature: crate::web::sys::features::GpuComputePassEncoderSetImmediates,
        range_offset: u32,
        data: &[u8],
        data_offset: u64,
    ) -> Result<(), JsError> {
        let _ = (feature, range_offset, data, data_offset);
        match self.absent {}
    }

    /// `GPUComputePassEncoder.setImmediates`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.GPUComputePassEncoder.setImmediates`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setImmediates", throws))]
    pub fn set_immediates_with_data_offset_and_data_size(
        &self,
        feature: crate::web::sys::features::GpuComputePassEncoderSetImmediates,
        range_offset: u32,
        data: &[u8],
        data_offset: u64,
        data_size: u64,
    ) -> Result<(), JsError> {
        let _ = (feature, range_offset, data, data_offset, data_size);
        match self.absent {}
    }
}

/// `GPURenderPassEncoder`: [MDN](https://developer.mozilla.org/docs/Web/API/GPURenderPassEncoder).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPURenderPassEncoder"))]
pub struct GpuRenderPassEncoder {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuRenderPassEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuRenderPassEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuRenderPassEncoder {}

impl Handle for GpuRenderPassEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuRenderPassEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPURenderPassEncoder"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
