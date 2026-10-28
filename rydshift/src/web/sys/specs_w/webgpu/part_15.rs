// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GpuCommandEncoder {
    /// `GPUCommandEncoder.beginRenderPass`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder.beginRenderPass`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "beginRenderPass", throws))]
    pub fn begin_render_pass(
        &self,
        descriptor: &GpuRenderPassDescriptor,
    ) -> Result<GpuRenderPassEncoder, JsError> {
        let _ = descriptor;
        match self.absent {}
    }

    /// `GPUCommandEncoder.beginComputePass`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder.beginComputePass`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "beginComputePass"))]
    pub fn begin_compute_pass(&self) -> GpuComputePassEncoder {
        match self.absent {}
    }

    /// `GPUCommandEncoder.beginComputePass`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder.beginComputePass`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "beginComputePass"))]
    pub fn begin_compute_pass_with_descriptor(
        &self,
        descriptor: &GpuComputePassDescriptor,
    ) -> GpuComputePassEncoder {
        let _ = descriptor;
        match self.absent {}
    }

    /// `GPUCommandEncoder.copyBufferToBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder.copyBufferToBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "copyBufferToBuffer", throws))]
    pub fn copy_buffer_to_buffer_with_gpu_buffer_and_gpu_buffer(
        &self,
        source: &GpuBuffer,
        destination: &GpuBuffer,
    ) -> Result<(), JsError> {
        let _ = (source, destination);
        match self.absent {}
    }

    /// `GPUCommandEncoder.copyBufferToBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder.copyBufferToBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "copyBufferToBuffer", throws))]
    pub fn copy_buffer_to_buffer_with_gpu_buffer_and_gpu_buffer_and_gpu_size_64(
        &self,
        source: &GpuBuffer,
        destination: &GpuBuffer,
        size: u64,
    ) -> Result<(), JsError> {
        let _ = (source, destination, size);
        match self.absent {}
    }

    /// `GPUCommandEncoder.copyBufferToBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder.copyBufferToBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "copyBufferToBuffer", throws))]
    pub fn copy_buffer_to_buffer_with_gpu_buffer_and_gpu_size_64_and_gpu_buffer_and_gpu_size_64(
        &self,
        source: &GpuBuffer,
        source_offset: u64,
        destination: &GpuBuffer,
        destination_offset: u64,
    ) -> Result<(), JsError> {
        let _ = (source, source_offset, destination, destination_offset);
        match self.absent {}
    }

    /// `GPUCommandEncoder.copyBufferToBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder.copyBufferToBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "copyBufferToBuffer", throws))]
    pub fn copy_buffer_to_buffer_with_gpu_buffer_and_gpu_size_64_and_gpu_buffer_and_gpu_size_64_and_gpu_size_64(
        &self,
        source: &GpuBuffer,
        source_offset: u64,
        destination: &GpuBuffer,
        destination_offset: u64,
        size: u64,
    ) -> Result<(), JsError> {
        let _ = (source, source_offset, destination, destination_offset, size);
        match self.absent {}
    }

    /// `GPUCommandEncoder.copyBufferToTexture`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder.copyBufferToTexture`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "copyBufferToTexture", throws))]
    pub fn copy_buffer_to_texture(
        &self,
        source: &GpuTexelCopyBufferInfo,
        destination: &GpuTexelCopyTextureInfo,
        copy_size: GpuExtent3D,
    ) -> Result<(), JsError> {
        let _ = (source, destination, copy_size);
        match self.absent {}
    }

    /// `GPUCommandEncoder.copyTextureToBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder.copyTextureToBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "copyTextureToBuffer", throws))]
    pub fn copy_texture_to_buffer(
        &self,
        source: &GpuTexelCopyTextureInfo,
        destination: &GpuTexelCopyBufferInfo,
        copy_size: GpuExtent3D,
    ) -> Result<(), JsError> {
        let _ = (source, destination, copy_size);
        match self.absent {}
    }

    /// `GPUCommandEncoder.copyTextureToTexture`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder.copyTextureToTexture`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "copyTextureToTexture", throws))]
    pub fn copy_texture_to_texture(
        &self,
        source: &GpuTexelCopyTextureInfo,
        destination: &GpuTexelCopyTextureInfo,
        copy_size: GpuExtent3D,
    ) -> Result<(), JsError> {
        let _ = (source, destination, copy_size);
        match self.absent {}
    }
}
