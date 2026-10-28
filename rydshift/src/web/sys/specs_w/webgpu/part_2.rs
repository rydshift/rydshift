// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GpuSupportedLimits {
    /// `GPUSupportedLimits.maxComputeWorkgroupStorageSize`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxComputeWorkgroupStorageSize`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "maxComputeWorkgroupStorageSize")
    )]
    pub fn max_compute_workgroup_storage_size(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxComputeInvocationsPerWorkgroup`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxComputeInvocationsPerWorkgroup`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "maxComputeInvocationsPerWorkgroup")
    )]
    pub fn max_compute_invocations_per_workgroup(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxComputeWorkgroupSizeX`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxComputeWorkgroupSizeX`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxComputeWorkgroupSizeX"))]
    pub fn max_compute_workgroup_size_x(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxComputeWorkgroupSizeY`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxComputeWorkgroupSizeY`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxComputeWorkgroupSizeY"))]
    pub fn max_compute_workgroup_size_y(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxComputeWorkgroupSizeZ`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxComputeWorkgroupSizeZ`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxComputeWorkgroupSizeZ"))]
    pub fn max_compute_workgroup_size_z(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxComputeWorkgroupsPerDimension`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxComputeWorkgroupsPerDimension`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "maxComputeWorkgroupsPerDimension")
    )]
    pub fn max_compute_workgroups_per_dimension(&self) -> u32 {
        match self.absent {}
    }
}

/// `GPUSupportedFeatures`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUSupportedFeatures).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedFeatures`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUSupportedFeatures"))]
pub struct GpuSupportedFeatures {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuSupportedFeatures {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuSupportedFeatures {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuSupportedFeatures {}

impl Handle for GpuSupportedFeatures {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuSupportedFeatures {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUSupportedFeatures"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuSupportedFeatures {
    /// `GPUSupportedFeatures.size`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedFeatures.size`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedFeatures.has`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedFeatures.has`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "has"))]
    pub fn has(&self, value: &str) -> bool {
        let _ = value;
        match self.absent {}
    }

    /// `GPUSupportedFeatures.values`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedFeatures.values`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "values"))]
    pub fn values(&self) -> Vec<String> {
        match self.absent {}
    }
}

/// `WGSLLanguageFeatures`: [MDN](https://developer.mozilla.org/docs/Web/API/WGSLLanguageFeatures).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WGSLLanguageFeatures`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WGSLLanguageFeatures"))]
pub struct WgslLanguageFeatures {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WgslLanguageFeatures {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WgslLanguageFeatures {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WgslLanguageFeatures {}

impl Handle for WgslLanguageFeatures {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WgslLanguageFeatures {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WGSLLanguageFeatures"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WgslLanguageFeatures {
    /// `WGSLLanguageFeatures.size`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WGSLLanguageFeatures.size`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `WGSLLanguageFeatures.has`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WGSLLanguageFeatures.has`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "has"))]
    pub fn has(&self, value: &str) -> bool {
        let _ = value;
        match self.absent {}
    }

    /// `WGSLLanguageFeatures.values`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WGSLLanguageFeatures.values`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "values"))]
    pub fn values(&self) -> Vec<String> {
        match self.absent {}
    }
}
