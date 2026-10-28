// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `GPUExternalTexture`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUExternalTexture).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUExternalTexture`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUExternalTexture"))]
pub struct GpuExternalTexture {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuExternalTexture {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuExternalTexture {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuExternalTexture {}

impl Handle for GpuExternalTexture {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuExternalTexture {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUExternalTexture"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuExternalTexture {
    /// `GPUExternalTexture.label`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUExternalTexture.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `GPUExternalTexture.label`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUExternalTexture.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `GPUSampler`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUSampler).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSampler`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUSampler"))]
pub struct GpuSampler {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuSampler {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuSampler {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuSampler {}

impl Handle for GpuSampler {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuSampler {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUSampler"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuSampler {
    /// `GPUSampler.label`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSampler.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `GPUSampler.label`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSampler.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `GPUBindGroupLayout`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUBindGroupLayout).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBindGroupLayout`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUBindGroupLayout"))]
pub struct GpuBindGroupLayout {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuBindGroupLayout {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuBindGroupLayout {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuBindGroupLayout {}

impl Handle for GpuBindGroupLayout {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuBindGroupLayout {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUBindGroupLayout"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuBindGroupLayout {
    /// `GPUBindGroupLayout.label`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBindGroupLayout.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `GPUBindGroupLayout.label`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBindGroupLayout.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
