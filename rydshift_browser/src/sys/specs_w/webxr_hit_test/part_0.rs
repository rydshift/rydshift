// What `webxr-hit-test` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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
