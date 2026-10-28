// What `webxr` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.xr`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.xr`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "xr"))]
    pub fn xr(&self, feature: crate::web::sys::features::NavigatorXr) -> XrSystem {
        let _ = feature;
        match self.absent {}
    }
}

impl WebGlRenderingContext {
    /// `WebGLRenderingContext.makeXRCompatible`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WebGLRenderingContext.makeXRCompatible`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "makeXRCompatible", throws, promise)
    )]
    pub fn make_xr_compatible(
        &self,
        feature: crate::web::sys::features::WebGlRenderingContextMakeXrCompatible,
    ) -> Promised<Result<(), JsError>> {
        let _ = feature;
        match self.absent {}
    }
}

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.makeXRCompatible`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WebGL2RenderingContext.makeXRCompatible`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "makeXRCompatible", throws, promise)
    )]
    pub fn make_xr_compatible(
        &self,
        feature: crate::web::sys::features::WebGl2RenderingContextMakeXrCompatible,
    ) -> Promised<Result<(), JsError>> {
        let _ = feature;
        match self.absent {}
    }
}

/// `XRSystem`: [MDN](https://developer.mozilla.org/docs/Web/API/XRSystem).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSystem`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRSystem"))]
pub struct XrSystem {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for XrSystem {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for XrSystem {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrSystem {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrSystem {}

impl Handle for XrSystem {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrSystem {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRSystem"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrSystem {
    /// `XRSystem.isSessionSupported`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSystem.isSessionSupported`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "isSessionSupported", throws, promise)
    )]
    pub fn is_session_supported(&self, mode: XrSessionMode) -> Promised<Result<bool, JsError>> {
        let _ = mode;
        match self.absent {}
    }

    /// `XRSystem.requestSession`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSystem.requestSession`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "requestSession", throws, promise)
    )]
    pub fn request_session(&self, mode: XrSessionMode) -> Promised<Result<XrSession, JsError>> {
        let _ = mode;
        match self.absent {}
    }

    /// `XRSystem.requestSession`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSystem.requestSession`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "requestSession", throws, promise)
    )]
    pub fn request_session_with_options(
        &self,
        mode: XrSessionMode,
        options: &XrSessionInit,
    ) -> Promised<Result<XrSession, JsError>> {
        let _ = (mode, options);
        match self.absent {}
    }

    /// `XRSystem.ondevicechange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSystem.devicechange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ondevicechange"))]
    pub fn ondevicechange(&self) -> JsValue {
        match self.absent {}
    }

    /// `XRSystem.ondevicechange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSystem.devicechange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ondevicechange"))]
    pub fn set_ondevicechange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `XRSession`: [MDN](https://developer.mozilla.org/docs/Web/API/XRSession).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRSession"))]
pub struct XrSession {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for XrSession {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for XrSession {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrSession {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrSession {}

impl Handle for XrSession {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrSession {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRSession"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
