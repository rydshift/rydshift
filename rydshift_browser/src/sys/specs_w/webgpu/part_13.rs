// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GpuPipelineError {
    /// `new GPUPipelineError(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUPipelineError.GPUPipelineError`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "GPUPipelineError", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::features::GpuPipelineError,
    ) -> Result<GpuPipelineError, JsError> {
        let _ = feature;
        match scope.absent {}
    }

    /// `new GPUPipelineError(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUPipelineError.GPUPipelineError`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "GPUPipelineError", throws))]
    pub fn new_with_message(
        scope: &Global,
        feature: crate::features::GpuPipelineError,
        message: &str,
    ) -> Result<GpuPipelineError, JsError> {
        let _ = (feature, message);
        match scope.absent {}
    }

    /// `new GPUPipelineError(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUPipelineError.GPUPipelineError`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "GPUPipelineError", throws))]
    pub fn new_with_message_and_options(
        scope: &Global,
        feature: crate::features::GpuPipelineError,
        message: &str,
        options: &GpuPipelineErrorInit,
    ) -> Result<GpuPipelineError, JsError> {
        let _ = (feature, message, options);
        match scope.absent {}
    }

    /// `GPUPipelineError.reason`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUPipelineError.reason`).
    #[cfg_attr(rydshift, rydshift::host(getter = "reason"))]
    pub fn reason(&self) -> GpuPipelineErrorReason {
        match self.absent {}
    }
}

/// `GPUComputePipeline`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUComputePipeline).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePipeline`).
#[cfg_attr(rydshift, rydshift::host(interface = "GPUComputePipeline"))]
pub struct GpuComputePipeline {
    pub(in crate::sys) absent: Absent,
}

impl Clone for GpuComputePipeline {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuComputePipeline {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuComputePipeline {}

impl Handle for GpuComputePipeline {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuComputePipeline {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "GPUComputePipeline"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuComputePipeline {
    /// `GPUComputePipeline.label`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePipeline.label`).
    #[cfg_attr(rydshift, rydshift::host(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `GPUComputePipeline.label`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePipeline.label`).
    #[cfg_attr(rydshift, rydshift::host(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `GPUComputePipeline.getBindGroupLayout`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePipeline.getBindGroupLayout`).
    #[cfg_attr(rydshift, rydshift::host(method = "getBindGroupLayout"))]
    pub fn get_bind_group_layout(&self, index: u32) -> GpuBindGroupLayout {
        let _ = index;
        match self.absent {}
    }
}

/// `GPURenderPipeline`: [MDN](https://developer.mozilla.org/docs/Web/API/GPURenderPipeline).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPipeline`).
#[cfg_attr(rydshift, rydshift::host(interface = "GPURenderPipeline"))]
pub struct GpuRenderPipeline {
    pub(in crate::sys) absent: Absent,
}

impl Clone for GpuRenderPipeline {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuRenderPipeline {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuRenderPipeline {}

impl Handle for GpuRenderPipeline {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuRenderPipeline {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "GPURenderPipeline"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuRenderPipeline {
    /// `GPURenderPipeline.label`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPipeline.label`).
    #[cfg_attr(rydshift, rydshift::host(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `GPURenderPipeline.label`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPipeline.label`).
    #[cfg_attr(rydshift, rydshift::host(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `GPURenderPipeline.getBindGroupLayout`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPipeline.getBindGroupLayout`).
    #[cfg_attr(rydshift, rydshift::host(method = "getBindGroupLayout"))]
    pub fn get_bind_group_layout(&self, index: u32) -> GpuBindGroupLayout {
        let _ = index;
        match self.absent {}
    }
}
