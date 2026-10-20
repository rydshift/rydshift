// What `webxr-hit-test` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrTransientInputHitTestResult {
    /// `XRTransientInputHitTestResult.inputSource`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRTransientInputHitTestResult.inputSource`).
    #[cfg_attr(rydshift, rydshift::host(getter = "inputSource"))]
    pub fn input_source(&self) -> XrInputSource {
        match self.absent {}
    }

    /// `XRTransientInputHitTestResult.results`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRTransientInputHitTestResult.results`).
    #[cfg_attr(rydshift, rydshift::host(getter = "results"))]
    pub fn results(&self) -> Vec<XrHitTestResult> {
        match self.absent {}
    }
}

/// `XRRay`: [MDN](https://developer.mozilla.org/docs/Web/API/XRRay).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRRay`).
#[cfg_attr(rydshift, rydshift::host(interface = "XRRay"))]
pub struct XrRay {
    pub(in crate::sys) absent: Absent,
}

impl Clone for XrRay {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrRay {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrRay {}

impl Handle for XrRay {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrRay {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "XRRay"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrRay {
    /// `new XRRay(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRay.XRRay`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "XRRay", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::features::XrRay,
    ) -> Result<XrRay, XrRayConstructorError> {
        let _ = feature;
        match scope.absent {}
    }

    /// `new XRRay(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRay.XRRay`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "XRRay", throws))]
    pub fn new_with_dom_point_init(
        scope: &Window,
        feature: crate::features::XrRay,
        origin: &DomPointInit,
    ) -> Result<XrRay, XrRayConstructorError> {
        let _ = (feature, origin);
        match scope.absent {}
    }

    /// `new XRRay(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRay.XRRay`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "XRRay", throws))]
    pub fn new_with_dom_point_init_and_xr_ray_direction_init(
        scope: &Window,
        feature: crate::features::XrRay,
        origin: &DomPointInit,
        direction: &XrRayDirectionInit,
    ) -> Result<XrRay, XrRayConstructorError> {
        let _ = (feature, origin, direction);
        match scope.absent {}
    }

    /// `new XRRay(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRay.XRRay`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "XRRay", throws))]
    pub fn new_with_xr_rigid_transform(
        scope: &Window,
        feature: crate::features::XrRay,
        transform: &XrRigidTransform,
    ) -> Result<XrRay, XrRayConstructorError> {
        let _ = (feature, transform);
        match scope.absent {}
    }

    /// `XRRay.origin`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRay.origin`).
    #[cfg_attr(rydshift, rydshift::host(getter = "origin"))]
    pub fn origin(&self) -> DomPointReadOnly {
        match self.absent {}
    }

    /// `XRRay.direction`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRay.direction`).
    #[cfg_attr(rydshift, rydshift::host(getter = "direction"))]
    pub fn direction(&self) -> DomPointReadOnly {
        match self.absent {}
    }

    /// `XRRay.matrix`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRay.matrix`).
    #[cfg_attr(rydshift, rydshift::host(getter = "matrix"))]
    pub fn matrix(&self) -> JsValue {
        match self.absent {}
    }
}

impl XrSession {
    /// `XRSession.requestHitTestSource`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.requestHitTestSource`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "requestHitTestSource", throws, promise)
    )]
    pub fn request_hit_test_source(
        &self,
        feature: crate::features::XrSessionRequestHitTestSource,
        options: &XrHitTestOptionsInit,
    ) -> Promised<Result<XrHitTestSource, JsError>> {
        let _ = (feature, options);
        match self.absent {}
    }

    /// `XRSession.requestHitTestSourceForTransientInput`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.requestHitTestSourceForTransientInput`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "requestHitTestSourceForTransientInput", throws, promise)
    )]
    pub fn request_hit_test_source_for_transient_input(
        &self,
        feature: crate::features::XrSessionRequestHitTestSourceForTransientInput,
        options: &XrTransientInputHitTestOptionsInit,
    ) -> Promised<Result<XrTransientInputHitTestSource, JsError>> {
        let _ = (feature, options);
        match self.absent {}
    }
}

impl XrFrame {
    /// `XRFrame.getHitTestResults`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.getHitTestResults`).
    #[cfg_attr(rydshift, rydshift::host(method = "getHitTestResults", throws))]
    pub fn get_hit_test_results(
        &self,
        feature: crate::features::XrFrameGetHitTestResults,
        hit_test_source: &XrHitTestSource,
    ) -> Result<Vec<XrHitTestResult>, InvalidStateError> {
        let _ = (feature, hit_test_source);
        match self.absent {}
    }

    /// `XRFrame.getHitTestResultsForTransientInput`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.getHitTestResultsForTransientInput`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "getHitTestResultsForTransientInput", throws)
    )]
    pub fn get_hit_test_results_for_transient_input(
        &self,
        feature: crate::features::XrFrameGetHitTestResultsForTransientInput,
        hit_test_source: &XrTransientInputHitTestSource,
    ) -> Result<Vec<XrTransientInputHitTestResult>, InvalidStateError> {
        let _ = (feature, hit_test_source);
        match self.absent {}
    }
}

/// The dictionary `XRRayDirectionInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct XrRayDirectionInit {
    #[cfg_attr(rydshift, rydshift::host(member = "x"))]
    pub x: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "y"))]
    pub y: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "z"))]
    pub z: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "w"))]
    pub w: Option<f64>,
}
