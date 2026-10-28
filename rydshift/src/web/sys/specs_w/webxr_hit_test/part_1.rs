// What `webxr-hit-test` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrHitTestResult {
    /// `XRHitTestResult.getPose`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRHitTestResult.getPose`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getPose", throws))]
    pub fn get_pose(
        &self,
        base_space: &XrSpace,
    ) -> Result<Option<XrPose>, XrHitTestResultGetPoseError> {
        let _ = base_space;
        match self.absent {}
    }
}

/// `XRTransientInputHitTestResult`: [MDN](https://developer.mozilla.org/docs/Web/API/XRTransientInputHitTestResult).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRTransientInputHitTestResult`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "XRTransientInputHitTestResult")
)]
pub struct XrTransientInputHitTestResult {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for XrTransientInputHitTestResult {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrTransientInputHitTestResult {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrTransientInputHitTestResult {}

impl Handle for XrTransientInputHitTestResult {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrTransientInputHitTestResult {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "XRTransientInputHitTestResult")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrTransientInputHitTestResult {
    /// `XRTransientInputHitTestResult.inputSource`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRTransientInputHitTestResult.inputSource`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "inputSource"))]
    pub fn input_source(&self) -> XrInputSource {
        match self.absent {}
    }

    /// `XRTransientInputHitTestResult.results`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRTransientInputHitTestResult.results`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "results"))]
    pub fn results(&self) -> Vec<XrHitTestResult> {
        match self.absent {}
    }
}

/// `XRRay`: [MDN](https://developer.mozilla.org/docs/Web/API/XRRay).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRRay`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRRay"))]
pub struct XrRay {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for XrRay {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrRay {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrRay {}

impl Handle for XrRay {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrRay {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRRay"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrRay {
    /// `new XRRay(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRay.XRRay`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "XRRay", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::XrRay,
    ) -> Result<XrRay, XrRayConstructorError> {
        let _ = feature;
        match scope.absent {}
    }

    /// `new XRRay(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRay.XRRay`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "XRRay", throws))]
    pub fn new_with_dom_point_init(
        scope: &Window,
        feature: crate::web::sys::features::XrRay,
        origin: &DomPointInit,
    ) -> Result<XrRay, XrRayConstructorError> {
        let _ = (feature, origin);
        match scope.absent {}
    }

    /// `new XRRay(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRay.XRRay`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "XRRay", throws))]
    pub fn new_with_dom_point_init_and_xr_ray_direction_init(
        scope: &Window,
        feature: crate::web::sys::features::XrRay,
        origin: &DomPointInit,
        direction: &XrRayDirectionInit,
    ) -> Result<XrRay, XrRayConstructorError> {
        let _ = (feature, origin, direction);
        match scope.absent {}
    }

    /// `new XRRay(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRay.XRRay`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "XRRay", throws))]
    pub fn new_with_xr_rigid_transform(
        scope: &Window,
        feature: crate::web::sys::features::XrRay,
        transform: &XrRigidTransform,
    ) -> Result<XrRay, XrRayConstructorError> {
        let _ = (feature, transform);
        match scope.absent {}
    }

    /// `XRRay.origin`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRay.origin`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "origin"))]
    pub fn origin(&self) -> DomPointReadOnly {
        match self.absent {}
    }

    /// `XRRay.direction`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRay.direction`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "direction"))]
    pub fn direction(&self) -> DomPointReadOnly {
        match self.absent {}
    }

    /// `XRRay.matrix`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRay.matrix`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "matrix"))]
    pub fn matrix(&self) -> JsValue {
        match self.absent {}
    }
}

/// The dictionary `XRHitTestOptionsInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct XrHitTestOptionsInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "space"))]
    pub space: XrSpace,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "entityTypes"))]
    pub entity_types: Option<Vec<XrHitTestTrackableType>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "offsetRay"))]
    pub offset_ray: Option<XrRay>,
}

/// The dictionary `XRTransientInputHitTestOptionsInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct XrTransientInputHitTestOptionsInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "profile"))]
    pub profile: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "entityTypes"))]
    pub entity_types: Option<Vec<XrHitTestTrackableType>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "offsetRay"))]
    pub offset_ray: Option<XrRay>,
}
