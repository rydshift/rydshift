// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GpuQuerySet {
    /// `GPUQuerySet.destroy`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUQuerySet.destroy`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "destroy"))]
    pub fn destroy(&self) {
        match self.absent {}
    }

    /// `GPUQuerySet.type`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUQuerySet.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> GpuQueryType {
        match self.absent {}
    }

    /// `GPUQuerySet.count`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUQuerySet.count`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "count"))]
    pub fn count(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUQuerySet.label`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUQuerySet.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `GPUQuerySet.label`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUQuerySet.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `GPUCanvasContext`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUCanvasContext).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCanvasContext`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUCanvasContext"))]
pub struct GpuCanvasContext {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuCanvasContext {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuCanvasContext {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuCanvasContext {}

impl Handle for GpuCanvasContext {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuCanvasContext {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUCanvasContext"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuCanvasContext {
    /// `GPUCanvasContext.canvas`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCanvasContext.canvas`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "canvas"))]
    pub fn canvas(&self) -> HtmlCanvasElementOrOffscreenCanvas {
        match self.absent {}
    }

    /// `GPUCanvasContext.configure`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCanvasContext.configure`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "configure", throws))]
    pub fn configure(&self, configuration: &GpuCanvasConfiguration) -> Result<(), JsError> {
        let _ = configuration;
        match self.absent {}
    }

    /// `GPUCanvasContext.unconfigure`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCanvasContext.unconfigure`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "unconfigure"))]
    pub fn unconfigure(&self) {
        match self.absent {}
    }

    /// `GPUCanvasContext.getConfiguration`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCanvasContext.getConfiguration`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getConfiguration"))]
    pub fn get_configuration(
        &self,
        feature: crate::web::sys::features::GpuCanvasContextGetConfiguration,
    ) -> Option<GpuCanvasConfiguration> {
        let _ = feature;
        match self.absent {}
    }

    /// `GPUCanvasContext.getCurrentTexture`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCanvasContext.getCurrentTexture`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getCurrentTexture", throws))]
    pub fn get_current_texture(&self) -> Result<GpuTexture, JsError> {
        match self.absent {}
    }
}

/// `GPUDeviceLostInfo`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUDeviceLostInfo).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDeviceLostInfo`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUDeviceLostInfo"))]
pub struct GpuDeviceLostInfo {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuDeviceLostInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuDeviceLostInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuDeviceLostInfo {}

impl Handle for GpuDeviceLostInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuDeviceLostInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUDeviceLostInfo"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuDeviceLostInfo {
    /// `GPUDeviceLostInfo.reason`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDeviceLostInfo.reason`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "reason"))]
    pub fn reason(&self) -> GpuDeviceLostReason {
        match self.absent {}
    }

    /// `GPUDeviceLostInfo.message`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUDeviceLostInfo.message`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "message"))]
    pub fn message(&self) -> String {
        match self.absent {}
    }
}
