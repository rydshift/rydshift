// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GpuDevice {
    /// `GPUDevice.createBindGroupLayout`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.createBindGroupLayout`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createBindGroupLayout", throws))]
    pub fn create_bind_group_layout(
        &self,
        descriptor: &GpuBindGroupLayoutDescriptor,
    ) -> Result<GpuBindGroupLayout, JsError> {
        let _ = descriptor;
        match self.absent {}
    }

    /// `GPUDevice.createPipelineLayout`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.createPipelineLayout`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createPipelineLayout"))]
    pub fn create_pipeline_layout(
        &self,
        descriptor: &GpuPipelineLayoutDescriptor,
    ) -> GpuPipelineLayout {
        let _ = descriptor;
        match self.absent {}
    }

    /// `GPUDevice.createBindGroup`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.createBindGroup`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createBindGroup"))]
    pub fn create_bind_group(&self, descriptor: &GpuBindGroupDescriptor) -> GpuBindGroup {
        let _ = descriptor;
        match self.absent {}
    }

    /// `GPUDevice.createShaderModule`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.createShaderModule`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createShaderModule"))]
    pub fn create_shader_module(&self, descriptor: &GpuShaderModuleDescriptor) -> GpuShaderModule {
        let _ = descriptor;
        match self.absent {}
    }

    /// `GPUDevice.createComputePipeline`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.createComputePipeline`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createComputePipeline"))]
    pub fn create_compute_pipeline(
        &self,
        descriptor: &GpuComputePipelineDescriptor,
    ) -> GpuComputePipeline {
        let _ = descriptor;
        match self.absent {}
    }

    /// `GPUDevice.createRenderPipeline`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.createRenderPipeline`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createRenderPipeline", throws))]
    pub fn create_render_pipeline(
        &self,
        descriptor: &GpuRenderPipelineDescriptor,
    ) -> Result<GpuRenderPipeline, JsError> {
        let _ = descriptor;
        match self.absent {}
    }

    /// `GPUDevice.createComputePipelineAsync`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.createComputePipelineAsync`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "createComputePipelineAsync", throws, promise)
    )]
    pub fn create_compute_pipeline_async(
        &self,
        descriptor: &GpuComputePipelineDescriptor,
    ) -> Promised<Result<GpuComputePipeline, JsError>> {
        let _ = descriptor;
        match self.absent {}
    }

    /// `GPUDevice.createRenderPipelineAsync`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.createRenderPipelineAsync`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "createRenderPipelineAsync", throws, promise)
    )]
    pub fn create_render_pipeline_async(
        &self,
        descriptor: &GpuRenderPipelineDescriptor,
    ) -> Promised<Result<GpuRenderPipeline, JsError>> {
        let _ = descriptor;
        match self.absent {}
    }

    /// `GPUDevice.createCommandEncoder`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.createCommandEncoder`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createCommandEncoder"))]
    pub fn create_command_encoder(&self) -> GpuCommandEncoder {
        match self.absent {}
    }

    /// `GPUDevice.createCommandEncoder`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.createCommandEncoder`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createCommandEncoder"))]
    pub fn create_command_encoder_with_descriptor(
        &self,
        descriptor: &GpuCommandEncoderDescriptor,
    ) -> GpuCommandEncoder {
        let _ = descriptor;
        match self.absent {}
    }
}
