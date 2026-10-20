// What `anchors` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrHitTestResult {
    /// `XRHitTestResult.createAnchor`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRHitTestResult.createAnchor`).
    #[cfg_attr(rydshift, rydshift::host(method = "createAnchor", throws, promise))]
    pub fn create_anchor(
        &self,
        feature: crate::features::XrHitTestResultCreateAnchor,
    ) -> Promised<Result<XrAnchor, JsError>> {
        let _ = feature;
        match self.absent {}
    }
}

/// `XRAnchor`: [MDN](https://developer.mozilla.org/docs/Web/API/XRAnchor).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRAnchor`).
#[cfg_attr(rydshift, rydshift::host(interface = "XRAnchor"))]
pub struct XrAnchor {
    pub(in crate::sys) absent: Absent,
}

impl Clone for XrAnchor {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrAnchor {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrAnchor {}

impl Handle for XrAnchor {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrAnchor {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "XRAnchor"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrAnchor {
    /// `XRAnchor.anchorSpace`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRAnchor.anchorSpace`).
    #[cfg_attr(rydshift, rydshift::host(getter = "anchorSpace"))]
    pub fn anchor_space(&self) -> XrSpace {
        match self.absent {}
    }

    /// `XRAnchor.delete`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRAnchor.delete`).
    #[cfg_attr(rydshift, rydshift::host(method = "delete"))]
    pub fn delete(&self) {
        match self.absent {}
    }
}

/// `XRAnchorSet`: [MDN](https://developer.mozilla.org/docs/Web/API/XRAnchorSet).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRAnchorSet`).
#[cfg_attr(rydshift, rydshift::host(interface = "XRAnchorSet"))]
pub struct XrAnchorSet {
    pub(in crate::sys) absent: Absent,
}

impl Clone for XrAnchorSet {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrAnchorSet {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrAnchorSet {}

impl Handle for XrAnchorSet {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrAnchorSet {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "XRAnchorSet"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrAnchorSet {
    /// `XRAnchorSet.size`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRAnchorSet.size`).
    #[cfg_attr(rydshift, rydshift::host(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `XRAnchorSet.has`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRAnchorSet.has`).
    #[cfg_attr(rydshift, rydshift::host(method = "has"))]
    pub fn has(&self, value: &XrAnchor) -> bool {
        let _ = value;
        match self.absent {}
    }

    /// `XRAnchorSet.values`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRAnchorSet.values`).
    #[cfg_attr(rydshift, rydshift::host(method = "values"))]
    pub fn values(&self) -> Vec<XrAnchor> {
        match self.absent {}
    }
}

impl XrFrame {
    /// `XRFrame.createAnchor`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.createAnchor`).
    #[cfg_attr(rydshift, rydshift::host(method = "createAnchor", throws, promise))]
    pub fn create_anchor(
        &self,
        feature: crate::features::XrFrameCreateAnchor,
        pose: &XrRigidTransform,
        space: &XrSpace,
    ) -> Promised<Result<XrAnchor, JsError>> {
        let _ = (feature, pose, space);
        match self.absent {}
    }

    /// `XRFrame.trackedAnchors`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.trackedAnchors`).
    #[cfg_attr(rydshift, rydshift::host(getter = "trackedAnchors"))]
    pub fn tracked_anchors(&self, feature: crate::features::XrFrameTrackedAnchors) -> XrAnchorSet {
        let _ = feature;
        match self.absent {}
    }
}
