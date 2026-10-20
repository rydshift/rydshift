// What `webxr-lighting-estimation` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `XRLightProbe`: [MDN](https://developer.mozilla.org/docs/Web/API/XRLightProbe).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightProbe`).
#[cfg_attr(rydshift, rydshift::host(interface = "XRLightProbe"))]
pub struct XrLightProbe {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for XrLightProbe {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for XrLightProbe {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrLightProbe {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrLightProbe {}

impl Handle for XrLightProbe {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrLightProbe {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "XRLightProbe"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrLightProbe {
    /// `XRLightProbe.probeSpace`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightProbe.probeSpace`).
    #[cfg_attr(rydshift, rydshift::host(getter = "probeSpace"))]
    pub fn probe_space(&self) -> XrSpace {
        match self.absent {}
    }

    /// `XRLightProbe.onreflectionchange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightProbe.reflectionchange_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onreflectionchange"))]
    pub fn onreflectionchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `XRLightProbe.onreflectionchange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightProbe.reflectionchange_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onreflectionchange"))]
    pub fn set_onreflectionchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `XRLightEstimate`: [MDN](https://developer.mozilla.org/docs/Web/API/XRLightEstimate).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightEstimate`).
#[cfg_attr(rydshift, rydshift::host(interface = "XRLightEstimate"))]
pub struct XrLightEstimate {
    pub(in crate::sys) absent: Absent,
}

impl Clone for XrLightEstimate {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrLightEstimate {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrLightEstimate {}

impl Handle for XrLightEstimate {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrLightEstimate {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "XRLightEstimate"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrLightEstimate {
    /// `XRLightEstimate.sphericalHarmonicsCoefficients`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightEstimate.sphericalHarmonicsCoefficients`).
    #[cfg_attr(rydshift, rydshift::host(getter = "sphericalHarmonicsCoefficients"))]
    pub fn spherical_harmonics_coefficients(&self) -> JsValue {
        match self.absent {}
    }

    /// `XRLightEstimate.primaryLightDirection`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightEstimate.primaryLightDirection`).
    #[cfg_attr(rydshift, rydshift::host(getter = "primaryLightDirection"))]
    pub fn primary_light_direction(&self) -> DomPointReadOnly {
        match self.absent {}
    }

    /// `XRLightEstimate.primaryLightIntensity`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightEstimate.primaryLightIntensity`).
    #[cfg_attr(rydshift, rydshift::host(getter = "primaryLightIntensity"))]
    pub fn primary_light_intensity(&self) -> DomPointReadOnly {
        match self.absent {}
    }
}

impl XrSession {
    /// `XRSession.requestLightProbe`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.requestLightProbe`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "requestLightProbe", throws, promise)
    )]
    pub fn request_light_probe(
        &self,
        feature: crate::features::XrSessionRequestLightProbe,
    ) -> Promised<Result<XrLightProbe, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `XRSession.requestLightProbe`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.requestLightProbe`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "requestLightProbe", throws, promise)
    )]
    pub fn request_light_probe_with_options(
        &self,
        feature: crate::features::XrSessionRequestLightProbe,
        options: &XrLightProbeInit,
    ) -> Promised<Result<XrLightProbe, JsError>> {
        let _ = (feature, options);
        match self.absent {}
    }

    /// `XRSession.preferredReflectionFormat`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.preferredReflectionFormat`).
    #[cfg_attr(rydshift, rydshift::host(getter = "preferredReflectionFormat"))]
    pub fn preferred_reflection_format(
        &self,
        feature: crate::features::XrSessionPreferredReflectionFormat,
    ) -> XrReflectionFormat {
        let _ = feature;
        match self.absent {}
    }
}

impl XrFrame {
    /// `XRFrame.getLightEstimate`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.getLightEstimate`).
    #[cfg_attr(rydshift, rydshift::host(method = "getLightEstimate", throws))]
    pub fn get_light_estimate(
        &self,
        feature: crate::features::XrFrameGetLightEstimate,
        light_probe: &XrLightProbe,
    ) -> Result<Option<XrLightEstimate>, InvalidStateError> {
        let _ = (feature, light_probe);
        match self.absent {}
    }
}
