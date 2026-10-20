// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WebGLContextEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLContextEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "WebGLContextEvent"))]
pub struct WebGlContextEvent {
    pub(in crate::sys) parent: Event,
}

impl std::ops::Deref for WebGlContextEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for WebGlContextEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlContextEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlContextEvent {}

impl Handle for WebGlContextEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlContextEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebGLContextEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WebGlContextEvent {
    /// `new WebGLContextEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "WebGLContextEvent", throws))]
    pub fn new(scope: &Global, type_: &str) -> Result<WebGlContextEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new WebGLContextEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "WebGLContextEvent", throws))]
    pub fn new_with_event_init(
        scope: &Global,
        type_: &str,
        event_init: &WebGlContextEventInit,
    ) -> Result<WebGlContextEvent, JsError> {
        let _ = (type_, event_init);
        match scope.absent {}
    }

    /// `WebGLContextEvent.statusMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "statusMessage"))]
    pub fn status_message(&self) -> String {
        match self.absent {}
    }
}

/// The dictionary `WebGLContextAttributes`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct WebGlContextAttributes {
    #[cfg_attr(rydshift, rydshift::host(member = "alpha"))]
    pub alpha: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "depth"))]
    pub depth: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "stencil"))]
    pub stencil: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "antialias"))]
    pub antialias: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "premultipliedAlpha"))]
    pub premultiplied_alpha: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "preserveDrawingBuffer"))]
    pub preserve_drawing_buffer: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "powerPreference"))]
    pub power_preference: Option<WebGlPowerPreference>,
    #[cfg_attr(rydshift, rydshift::host(member = "failIfMajorPerformanceCaveat"))]
    pub fail_if_major_performance_caveat: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "desynchronized"))]
    pub desynchronized: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "xrCompatible"))]
    pub xr_compatible: Option<bool>,
}

/// The dictionary `WebGLContextEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct WebGlContextEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "statusMessage"))]
    pub status_message: Option<String>,
}

/// The enumeration `WebGLPowerPreference`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WebGlPowerPreference {
    #[cfg_attr(rydshift, rydshift::host(value = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift::host(value = "low-power"))]
    LowPower,
    #[cfg_attr(rydshift, rydshift::host(value = "high-performance"))]
    HighPerformance,
}
