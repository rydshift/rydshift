// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `GPUBindGroup`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUBindGroup).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBindGroup`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUBindGroup"))]
pub struct GpuBindGroup {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuBindGroup {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuBindGroup {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuBindGroup {}

impl Handle for GpuBindGroup {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuBindGroup {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUBindGroup"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuBindGroup {
    /// `GPUBindGroup.label`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBindGroup.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `GPUBindGroup.label`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBindGroup.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `GPUPipelineLayout`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUPipelineLayout).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUPipelineLayout`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUPipelineLayout"))]
pub struct GpuPipelineLayout {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuPipelineLayout {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuPipelineLayout {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuPipelineLayout {}

impl Handle for GpuPipelineLayout {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuPipelineLayout {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUPipelineLayout"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuPipelineLayout {
    /// `GPUPipelineLayout.label`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUPipelineLayout.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `GPUPipelineLayout.label`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUPipelineLayout.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `GPUShaderModule`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUShaderModule).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUShaderModule`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUShaderModule"))]
pub struct GpuShaderModule {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuShaderModule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuShaderModule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuShaderModule {}

impl Handle for GpuShaderModule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuShaderModule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUShaderModule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuShaderModule {
    /// `GPUShaderModule.getCompilationInfo`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUShaderModule.getCompilationInfo`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getCompilationInfo", throws, promise)
    )]
    pub fn get_compilation_info(&self) -> Promised<Result<GpuCompilationInfo, JsError>> {
        match self.absent {}
    }

    /// `GPUShaderModule.label`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUShaderModule.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `GPUShaderModule.label`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUShaderModule.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
