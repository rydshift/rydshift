// What `requestidlecallback` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.requestIdleCallback`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.requestIdleCallback`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "requestIdleCallback", throws))]
    pub fn request_idle_callback(
        &self,
        feature: crate::web::sys::features::WindowRequestIdleCallback,
        callback: &JsFunction,
    ) -> Result<u32, JsError> {
        let _ = (feature, callback);
        match self.absent {}
    }

    /// `Window.requestIdleCallback`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.requestIdleCallback`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "requestIdleCallback", throws))]
    pub fn request_idle_callback_with_options(
        &self,
        feature: crate::web::sys::features::WindowRequestIdleCallback,
        callback: &JsFunction,
        options: &IdleRequestOptions,
    ) -> Result<u32, JsError> {
        let _ = (feature, callback, options);
        match self.absent {}
    }

    /// `Window.cancelIdleCallback`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.cancelIdleCallback`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "cancelIdleCallback"))]
    pub fn cancel_idle_callback(
        &self,
        feature: crate::web::sys::features::WindowCancelIdleCallback,
        handle: u32,
    ) {
        let _ = (feature, handle);
        match self.absent {}
    }
}

/// `IdleDeadline`: [MDN](https://developer.mozilla.org/docs/Web/API/IdleDeadline).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.IdleDeadline`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "IdleDeadline"))]
pub struct IdleDeadline {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for IdleDeadline {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for IdleDeadline {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for IdleDeadline {}

impl Handle for IdleDeadline {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for IdleDeadline {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "IdleDeadline"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl IdleDeadline {
    /// `IdleDeadline.timeRemaining`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.IdleDeadline.timeRemaining`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "timeRemaining"))]
    pub fn time_remaining(&self) -> f64 {
        match self.absent {}
    }

    /// `IdleDeadline.didTimeout`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.IdleDeadline.didTimeout`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "didTimeout"))]
    pub fn did_timeout(&self) -> bool {
        match self.absent {}
    }
}

/// The dictionary `IdleRequestOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct IdleRequestOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "timeout"))]
    pub timeout: Option<u32>,
}
