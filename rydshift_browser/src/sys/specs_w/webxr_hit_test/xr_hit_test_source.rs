// What `webxr-hit-test` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `XRHitTestSource`: [MDN](https://developer.mozilla.org/docs/Web/API/XRHitTestSource).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRHitTestSource`).
#[cfg_attr(rydshift, rydshift::host(interface = "XRHitTestSource"))]
pub struct XrHitTestSource {
    pub(in crate::sys) absent: Absent,
}

impl Clone for XrHitTestSource {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrHitTestSource {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrHitTestSource {}

impl Handle for XrHitTestSource {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrHitTestSource {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "XRHitTestSource"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrHitTestSource {
    /// `XRHitTestSource.cancel`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRHitTestSource.cancel`).
    #[cfg_attr(rydshift, rydshift::host(method = "cancel"))]
    pub fn cancel(&self) {
        match self.absent {}
    }
}

/// `XRTransientInputHitTestSource`: [MDN](https://developer.mozilla.org/docs/Web/API/XRTransientInputHitTestSource).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRTransientInputHitTestSource`).
#[cfg_attr(rydshift, rydshift::host(interface = "XRTransientInputHitTestSource"))]
pub struct XrTransientInputHitTestSource {
    pub(in crate::sys) absent: Absent,
}

impl Clone for XrTransientInputHitTestSource {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrTransientInputHitTestSource {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrTransientInputHitTestSource {}

impl Handle for XrTransientInputHitTestSource {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrTransientInputHitTestSource {
    #[cfg_attr(
        rydshift,
        rydshift::host(instance_of = "XRTransientInputHitTestSource")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrTransientInputHitTestSource {
    /// `XRTransientInputHitTestSource.cancel`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRTransientInputHitTestSource.cancel`).
    #[cfg_attr(rydshift, rydshift::host(method = "cancel"))]
    pub fn cancel(&self) {
        match self.absent {}
    }
}

/// `XRHitTestResult`: [MDN](https://developer.mozilla.org/docs/Web/API/XRHitTestResult).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRHitTestResult`).
#[cfg_attr(rydshift, rydshift::host(interface = "XRHitTestResult"))]
pub struct XrHitTestResult {
    pub(in crate::sys) absent: Absent,
}

impl Clone for XrHitTestResult {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrHitTestResult {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrHitTestResult {}

impl Handle for XrHitTestResult {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrHitTestResult {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "XRHitTestResult"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrHitTestResult {
    /// `XRHitTestResult.getPose`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRHitTestResult.getPose`).
    #[cfg_attr(rydshift, rydshift::host(method = "getPose", throws))]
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
#[cfg_attr(rydshift, rydshift::host(interface = "XRTransientInputHitTestResult"))]
pub struct XrTransientInputHitTestResult {
    pub(in crate::sys) absent: Absent,
}

impl Clone for XrTransientInputHitTestResult {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrTransientInputHitTestResult {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrTransientInputHitTestResult {}

impl Handle for XrTransientInputHitTestResult {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrTransientInputHitTestResult {
    #[cfg_attr(
        rydshift,
        rydshift::host(instance_of = "XRTransientInputHitTestResult")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
