// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `GPUCommandBuffer`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUCommandBuffer).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandBuffer`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUCommandBuffer"))]
pub struct GpuCommandBuffer {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuCommandBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuCommandBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuCommandBuffer {}

impl Handle for GpuCommandBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuCommandBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUCommandBuffer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuCommandBuffer {
    /// `GPUCommandBuffer.label`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandBuffer.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `GPUCommandBuffer.label`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandBuffer.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `GPUCommandEncoder`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUCommandEncoder).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCommandEncoder`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUCommandEncoder"))]
pub struct GpuCommandEncoder {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuCommandEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuCommandEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuCommandEncoder {}

impl Handle for GpuCommandEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuCommandEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUCommandEncoder"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
