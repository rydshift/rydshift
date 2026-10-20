// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `GPUInternalError`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUInternalError).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUInternalError`).
#[cfg_attr(rydshift, rydshift::host(interface = "GPUInternalError"))]
pub struct GpuInternalError {
    pub(in crate::sys) parent: GpuError,
}

impl std::ops::Deref for GpuInternalError {
    type Target = GpuError;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &GpuError {
        &self.parent
    }
}

impl Clone for GpuInternalError {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuInternalError {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuInternalError {}

impl Handle for GpuInternalError {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuInternalError {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "GPUInternalError"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuInternalError {
    /// `new GPUInternalError(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUInternalError.GPUInternalError`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "GPUInternalError", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::features::GpuInternalError,
        message: &str,
    ) -> Result<GpuInternalError, JsError> {
        let _ = (feature, message);
        match scope.absent {}
    }
}

/// `GPUUncapturedErrorEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUUncapturedErrorEvent).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUUncapturedErrorEvent`).
#[cfg_attr(rydshift, rydshift::host(interface = "GPUUncapturedErrorEvent"))]
pub struct GpuUncapturedErrorEvent {
    pub(in crate::sys) parent: Event,
}

impl std::ops::Deref for GpuUncapturedErrorEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for GpuUncapturedErrorEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuUncapturedErrorEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuUncapturedErrorEvent {}

impl Handle for GpuUncapturedErrorEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuUncapturedErrorEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "GPUUncapturedErrorEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuUncapturedErrorEvent {
    /// `new GPUUncapturedErrorEvent(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUUncapturedErrorEvent.GPUUncapturedErrorEvent`).
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "GPUUncapturedErrorEvent", throws)
    )]
    pub fn new(
        scope: &Global,
        feature: crate::features::GpuUncapturedErrorEvent,
        type_: &str,
        gpu_uncaptured_error_event_init_dict: &GpuUncapturedErrorEventInit,
    ) -> Result<GpuUncapturedErrorEvent, JsError> {
        let _ = (feature, type_, gpu_uncaptured_error_event_init_dict);
        match scope.absent {}
    }

    /// `GPUUncapturedErrorEvent.error`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUUncapturedErrorEvent.error`).
    #[cfg_attr(rydshift, rydshift::host(getter = "error"))]
    pub fn error(&self) -> JsValue {
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.gpu`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Navigator.gpu`).
    #[cfg_attr(rydshift, rydshift::host(getter = "gpu"))]
    pub fn gpu(&self, feature: crate::features::NavigatorGpu) -> Gpu {
        let _ = feature;
        match self.absent {}
    }
}

impl WorkerNavigator {
    /// `WorkerNavigator.gpu`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WorkerNavigator.gpu`).
    #[cfg_attr(rydshift, rydshift::host(getter = "gpu"))]
    pub fn gpu(&self, feature: crate::features::WorkerNavigatorGpu) -> Gpu {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `GPURequestAdapterOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GpuRequestAdapterOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "featureLevel"))]
    pub feature_level: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "powerPreference"))]
    pub power_preference: Option<GpuPowerPreference>,
    #[cfg_attr(rydshift, rydshift::host(member = "forceFallbackAdapter"))]
    pub force_fallback_adapter: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "xrCompatible"))]
    pub xr_compatible: Option<bool>,
}
