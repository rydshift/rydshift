// What `webxr` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrSession {
    /// `XRSession.onsqueeze`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.squeeze_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onsqueeze"))]
    pub fn onsqueeze(&self, feature: crate::features::XrSessionOnsqueeze) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `XRSession.onsqueeze`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.squeeze_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onsqueeze"))]
    pub fn set_onsqueeze(
        &self,
        feature: crate::features::XrSessionOnsqueeze,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `XRSession.onsqueezestart`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.squeezestart_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onsqueezestart"))]
    pub fn onsqueezestart(&self, feature: crate::features::XrSessionOnsqueezestart) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `XRSession.onsqueezestart`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.squeezestart_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onsqueezestart"))]
    pub fn set_onsqueezestart(
        &self,
        feature: crate::features::XrSessionOnsqueezestart,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `XRSession.onsqueezeend`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.squeezeend_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onsqueezeend"))]
    pub fn onsqueezeend(&self, feature: crate::features::XrSessionOnsqueezeend) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `XRSession.onsqueezeend`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.squeezeend_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onsqueezeend"))]
    pub fn set_onsqueezeend(
        &self,
        feature: crate::features::XrSessionOnsqueezeend,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `XRSession.onvisibilitychange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.visibilitychange_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onvisibilitychange"))]
    pub fn onvisibilitychange(&self) -> JsValue {
        match self.absent {}
    }

    /// `XRSession.onvisibilitychange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.visibilitychange_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onvisibilitychange"))]
    pub fn set_onvisibilitychange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `XRRenderState`: [MDN](https://developer.mozilla.org/docs/Web/API/XRRenderState).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRRenderState`).
#[cfg_attr(rydshift, rydshift::host(interface = "XRRenderState"))]
pub struct XrRenderState {
    pub(in crate::sys) absent: Absent,
}

impl Clone for XrRenderState {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrRenderState {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrRenderState {}

impl Handle for XrRenderState {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrRenderState {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "XRRenderState"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrRenderState {
    /// `XRRenderState.depthNear`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRenderState.depthNear`).
    #[cfg_attr(rydshift, rydshift::host(getter = "depthNear"))]
    pub fn depth_near(&self) -> f64 {
        match self.absent {}
    }

    /// `XRRenderState.depthFar`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRenderState.depthFar`).
    #[cfg_attr(rydshift, rydshift::host(getter = "depthFar"))]
    pub fn depth_far(&self) -> f64 {
        match self.absent {}
    }

    /// `XRRenderState.inlineVerticalFieldOfView`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRenderState.inlineVerticalFieldOfView`).
    #[cfg_attr(rydshift, rydshift::host(getter = "inlineVerticalFieldOfView"))]
    pub fn inline_vertical_field_of_view(&self) -> Option<f64> {
        match self.absent {}
    }

    /// `XRRenderState.baseLayer`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRenderState.baseLayer`).
    #[cfg_attr(rydshift, rydshift::host(getter = "baseLayer"))]
    pub fn base_layer(&self) -> Option<XrWebGlLayer> {
        match self.absent {}
    }
}

/// `XRFrame`: [MDN](https://developer.mozilla.org/docs/Web/API/XRFrame).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame`).
#[cfg_attr(rydshift, rydshift::host(interface = "XRFrame"))]
pub struct XrFrame {
    pub(in crate::sys) absent: Absent,
}

impl Clone for XrFrame {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrFrame {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrFrame {}

impl Handle for XrFrame {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrFrame {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "XRFrame"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
