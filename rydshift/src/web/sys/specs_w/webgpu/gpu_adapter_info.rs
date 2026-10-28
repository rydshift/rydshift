// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `GPUAdapterInfo`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUAdapterInfo).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUAdapterInfo`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUAdapterInfo"))]
pub struct GpuAdapterInfo {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuAdapterInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuAdapterInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuAdapterInfo {}

impl Handle for GpuAdapterInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuAdapterInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUAdapterInfo"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuAdapterInfo {
    /// `GPUAdapterInfo.vendor`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUAdapterInfo.vendor`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "vendor"))]
    pub fn vendor(&self) -> String {
        match self.absent {}
    }

    /// `GPUAdapterInfo.architecture`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUAdapterInfo.architecture`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "architecture"))]
    pub fn architecture(&self) -> String {
        match self.absent {}
    }

    /// `GPUAdapterInfo.device`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUAdapterInfo.device`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "device"))]
    pub fn device(&self) -> String {
        match self.absent {}
    }

    /// `GPUAdapterInfo.description`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUAdapterInfo.description`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `GPUAdapterInfo.subgroupMinSize`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.GPUAdapterInfo.subgroupMinSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "subgroupMinSize"))]
    pub fn subgroup_min_size(
        &self,
        feature: crate::web::sys::features::GpuAdapterInfoSubgroupMinSize,
    ) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `GPUAdapterInfo.subgroupMaxSize`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.GPUAdapterInfo.subgroupMaxSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "subgroupMaxSize"))]
    pub fn subgroup_max_size(
        &self,
        feature: crate::web::sys::features::GpuAdapterInfoSubgroupMaxSize,
    ) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `GPUAdapterInfo.isFallbackAdapter`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUAdapterInfo.isFallbackAdapter`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isFallbackAdapter"))]
    pub fn is_fallback_adapter(
        &self,
        feature: crate::web::sys::features::GpuAdapterInfoIsFallbackAdapter,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }
}

/// `GPU`: [MDN](https://developer.mozilla.org/docs/Web/API/GPU).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPU`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPU"))]
pub struct Gpu {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Gpu {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Gpu {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Gpu {}

impl Handle for Gpu {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Gpu {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPU"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Gpu {
    /// `GPU.requestAdapter`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPU.requestAdapter`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "requestAdapter", throws, promise)
    )]
    pub fn request_adapter(&self) -> Promised<Result<Option<GpuAdapter>, JsError>> {
        match self.absent {}
    }

    /// `GPU.requestAdapter`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPU.requestAdapter`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "requestAdapter", throws, promise)
    )]
    pub fn request_adapter_with_options(
        &self,
        options: &GpuRequestAdapterOptions,
    ) -> Promised<Result<Option<GpuAdapter>, JsError>> {
        let _ = options;
        match self.absent {}
    }

    /// `GPU.getPreferredCanvasFormat`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPU.getPreferredCanvasFormat`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getPreferredCanvasFormat"))]
    pub fn get_preferred_canvas_format(&self) -> GpuTextureFormat {
        match self.absent {}
    }

    /// `GPU.wgslLanguageFeatures`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPU.wgslLanguageFeatures`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "wgslLanguageFeatures"))]
    pub fn wgsl_language_features(&self) -> WgslLanguageFeatures {
        match self.absent {}
    }
}
