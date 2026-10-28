// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GpuDevice {
    /// `GPUDevice.features`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.features`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "features"))]
    pub fn features(&self) -> GpuSupportedFeatures {
        match self.absent {}
    }

    /// `GPUDevice.limits`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.limits`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "limits"))]
    pub fn limits(&self) -> GpuSupportedLimits {
        match self.absent {}
    }

    /// `GPUDevice.adapterInfo`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.adapterInfo`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "adapterInfo"))]
    pub fn adapter_info(
        &self,
        feature: crate::web::sys::features::GpuDeviceAdapterInfo,
    ) -> GpuAdapterInfo {
        let _ = feature;
        match self.absent {}
    }

    /// `GPUDevice.queue`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.queue`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "queue"))]
    pub fn queue(&self) -> GpuQueue {
        match self.absent {}
    }

    /// `GPUDevice.destroy`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.destroy`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "destroy"))]
    pub fn destroy(&self) {
        match self.absent {}
    }

    /// `GPUDevice.createBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.createBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createBuffer", throws))]
    pub fn create_buffer(&self, descriptor: &GpuBufferDescriptor) -> Result<GpuBuffer, JsError> {
        let _ = descriptor;
        match self.absent {}
    }

    /// `GPUDevice.createTexture`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.createTexture`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createTexture", throws))]
    pub fn create_texture(&self, descriptor: &GpuTextureDescriptor) -> Result<GpuTexture, JsError> {
        let _ = descriptor;
        match self.absent {}
    }

    /// `GPUDevice.createSampler`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.createSampler`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createSampler"))]
    pub fn create_sampler(&self) -> GpuSampler {
        match self.absent {}
    }

    /// `GPUDevice.createSampler`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.createSampler`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createSampler"))]
    pub fn create_sampler_with_descriptor(&self, descriptor: &GpuSamplerDescriptor) -> GpuSampler {
        let _ = descriptor;
        match self.absent {}
    }

    /// `GPUDevice.importExternalTexture`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.importExternalTexture`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "importExternalTexture", throws))]
    pub fn import_external_texture(
        &self,
        descriptor: &GpuExternalTextureDescriptor,
    ) -> Result<GpuExternalTexture, JsError> {
        let _ = descriptor;
        match self.absent {}
    }
}
