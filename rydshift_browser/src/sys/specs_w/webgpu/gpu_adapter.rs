// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `GPUAdapter`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUAdapter).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUAdapter`).
#[cfg_attr(rydshift, rydshift::host(interface = "GPUAdapter"))]
pub struct GpuAdapter {
    pub(in crate::sys) absent: Absent,
}

impl Clone for GpuAdapter {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuAdapter {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuAdapter {}

impl Handle for GpuAdapter {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuAdapter {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "GPUAdapter"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuAdapter {
    /// `GPUAdapter.features`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUAdapter.features`).
    #[cfg_attr(rydshift, rydshift::host(getter = "features"))]
    pub fn features(&self) -> GpuSupportedFeatures {
        match self.absent {}
    }

    /// `GPUAdapter.limits`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUAdapter.limits`).
    #[cfg_attr(rydshift, rydshift::host(getter = "limits"))]
    pub fn limits(&self) -> GpuSupportedLimits {
        match self.absent {}
    }

    /// `GPUAdapter.info`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUAdapter.info`).
    #[cfg_attr(rydshift, rydshift::host(getter = "info"))]
    pub fn info(&self, feature: crate::features::GpuAdapterInfo) -> GpuAdapterInfo {
        let _ = feature;
        match self.absent {}
    }

    /// `GPUAdapter.requestDevice`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUAdapter.requestDevice`).
    #[cfg_attr(rydshift, rydshift::host(method = "requestDevice", throws, promise))]
    pub fn request_device(&self) -> Promised<Result<GpuDevice, JsError>> {
        match self.absent {}
    }

    /// `GPUAdapter.requestDevice`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUAdapter.requestDevice`).
    #[cfg_attr(rydshift, rydshift::host(method = "requestDevice", throws, promise))]
    pub fn request_device_with_descriptor(
        &self,
        descriptor: &GpuDeviceDescriptor,
    ) -> Promised<Result<GpuDevice, JsError>> {
        let _ = descriptor;
        match self.absent {}
    }
}

/// `GPUDevice`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUDevice).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice`).
#[cfg_attr(rydshift, rydshift::host(interface = "GPUDevice"))]
pub struct GpuDevice {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for GpuDevice {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for GpuDevice {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuDevice {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuDevice {}

impl Handle for GpuDevice {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuDevice {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "GPUDevice"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
