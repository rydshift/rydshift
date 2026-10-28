// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GpuDevice {
    /// `GPUDevice.createRenderBundleEncoder`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.createRenderBundleEncoder`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "createRenderBundleEncoder", throws)
    )]
    pub fn create_render_bundle_encoder(
        &self,
        descriptor: &GpuRenderBundleEncoderDescriptor,
    ) -> Result<GpuRenderBundleEncoder, JsError> {
        let _ = descriptor;
        match self.absent {}
    }

    /// `GPUDevice.createQuerySet`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.createQuerySet`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createQuerySet", throws))]
    pub fn create_query_set(
        &self,
        descriptor: &GpuQuerySetDescriptor,
    ) -> Result<GpuQuerySet, JsError> {
        let _ = descriptor;
        match self.absent {}
    }

    /// `GPUDevice.lost`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.lost`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lost", throws, promise))]
    pub fn lost(&self) -> Promised<Result<GpuDeviceLostInfo, JsError>> {
        match self.absent {}
    }

    /// `GPUDevice.pushErrorScope`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.pushErrorScope`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "pushErrorScope"))]
    pub fn push_error_scope(&self, filter: GpuErrorFilter) {
        let _ = filter;
        match self.absent {}
    }

    /// `GPUDevice.popErrorScope`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.popErrorScope`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "popErrorScope", throws, promise)
    )]
    pub fn pop_error_scope(&self) -> Promised<Result<JsValue, JsError>> {
        match self.absent {}
    }

    /// `GPUDevice.onuncapturederror`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.uncapturederror_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onuncapturederror"))]
    pub fn onuncapturederror(
        &self,
        feature: crate::web::sys::features::GpuDeviceOnuncapturederror,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `GPUDevice.onuncapturederror`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.uncapturederror_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onuncapturederror"))]
    pub fn set_onuncapturederror(
        &self,
        feature: crate::web::sys::features::GpuDeviceOnuncapturederror,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `GPUDevice.label`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `GPUDevice.label`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDevice.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `GPUBuffer`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUBuffer).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBuffer`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUBuffer"))]
pub struct GpuBuffer {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuBuffer {}

impl Handle for GpuBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUBuffer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
