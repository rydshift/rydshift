// What `webxr-lighting-estimation` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrSession {
    /// `XRSession.requestLightProbe`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.requestLightProbe`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "requestLightProbe", throws, promise)
    )]
    pub fn request_light_probe(
        &self,
        feature: crate::web::sys::features::XrSessionRequestLightProbe,
    ) -> Promised<Result<XrLightProbe, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `XRSession.requestLightProbe`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.requestLightProbe`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "requestLightProbe", throws, promise)
    )]
    pub fn request_light_probe_with_options(
        &self,
        feature: crate::web::sys::features::XrSessionRequestLightProbe,
        options: &XrLightProbeInit,
    ) -> Promised<Result<XrLightProbe, JsError>> {
        let _ = (feature, options);
        match self.absent {}
    }

    /// `XRSession.preferredReflectionFormat`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.preferredReflectionFormat`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "preferredReflectionFormat"))]
    pub fn preferred_reflection_format(
        &self,
        feature: crate::web::sys::features::XrSessionPreferredReflectionFormat,
    ) -> XrReflectionFormat {
        let _ = feature;
        match self.absent {}
    }
}

impl XrFrame {
    /// `XRFrame.getLightEstimate`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.getLightEstimate`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getLightEstimate", throws))]
    pub fn get_light_estimate(
        &self,
        feature: crate::web::sys::features::XrFrameGetLightEstimate,
        light_probe: &XrLightProbe,
    ) -> Result<Option<XrLightEstimate>, InvalidStateError> {
        let _ = (feature, light_probe);
        match self.absent {}
    }
}

/// `XRLightProbe`: [MDN](https://developer.mozilla.org/docs/Web/API/XRLightProbe).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightProbe`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRLightProbe"))]
pub struct XrLightProbe {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for XrLightProbe {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for XrLightProbe {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrLightProbe {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrLightProbe {}

impl Handle for XrLightProbe {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrLightProbe {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRLightProbe"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrLightProbe {
    /// `XRLightProbe.probeSpace`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightProbe.probeSpace`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "probeSpace"))]
    pub fn probe_space(&self) -> XrSpace {
        match self.absent {}
    }

    /// `XRLightProbe.onreflectionchange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightProbe.reflectionchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onreflectionchange"))]
    pub fn onreflectionchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `XRLightProbe.onreflectionchange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightProbe.reflectionchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onreflectionchange"))]
    pub fn set_onreflectionchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `XRLightEstimate`: [MDN](https://developer.mozilla.org/docs/Web/API/XRLightEstimate).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightEstimate`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRLightEstimate"))]
pub struct XrLightEstimate {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for XrLightEstimate {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrLightEstimate {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrLightEstimate {}

impl Handle for XrLightEstimate {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrLightEstimate {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRLightEstimate"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrLightEstimate {
    /// `XRLightEstimate.sphericalHarmonicsCoefficients`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightEstimate.sphericalHarmonicsCoefficients`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "sphericalHarmonicsCoefficients")
    )]
    pub fn spherical_harmonics_coefficients(&self) -> JsValue {
        match self.absent {}
    }

    /// `XRLightEstimate.primaryLightDirection`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightEstimate.primaryLightDirection`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "primaryLightDirection"))]
    pub fn primary_light_direction(&self) -> DomPointReadOnly {
        match self.absent {}
    }

    /// `XRLightEstimate.primaryLightIntensity`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightEstimate.primaryLightIntensity`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "primaryLightIntensity"))]
    pub fn primary_light_intensity(&self) -> DomPointReadOnly {
        match self.absent {}
    }
}
