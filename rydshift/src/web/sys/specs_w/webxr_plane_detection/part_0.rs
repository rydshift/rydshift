// What `webxr-plane-detection` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrSession {
    /// `XRSession.initiateRoomCapture`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.initiateRoomCapture`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "initiateRoomCapture", throws, promise)
    )]
    pub fn initiate_room_capture(
        &self,
        feature: crate::web::sys::features::XrSessionInitiateRoomCapture,
    ) -> Promised<Result<(), JsError>> {
        let _ = feature;
        match self.absent {}
    }
}

impl XrFrame {
    /// `XRFrame.detectedPlanes`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.detectedPlanes`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "detectedPlanes"))]
    pub fn detected_planes(
        &self,
        feature: crate::web::sys::features::XrFrameDetectedPlanes,
    ) -> XrPlaneSet {
        let _ = feature;
        match self.absent {}
    }
}

/// `XRPlane`: [MDN](https://developer.mozilla.org/docs/Web/API/XRPlane).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRPlane`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRPlane"))]
pub struct XrPlane {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for XrPlane {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrPlane {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrPlane {}

impl Handle for XrPlane {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrPlane {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRPlane"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrPlane {
    /// `XRPlane.planeSpace`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRPlane.planeSpace`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "planeSpace"))]
    pub fn plane_space(&self) -> XrSpace {
        match self.absent {}
    }

    /// `XRPlane.polygon`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRPlane.polygon`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "polygon"))]
    pub fn polygon(&self) -> Vec<DomPointReadOnly> {
        match self.absent {}
    }

    /// `XRPlane.orientation`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRPlane.orientation`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "orientation"))]
    pub fn orientation(&self) -> Option<XrPlaneOrientation> {
        match self.absent {}
    }

    /// `XRPlane.lastChangedTime`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRPlane.lastChangedTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lastChangedTime"))]
    pub fn last_changed_time(&self) -> f64 {
        match self.absent {}
    }

    /// `XRPlane.semanticLabel`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRPlane.semanticLabel`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "semanticLabel"))]
    pub fn semantic_label(&self) -> Option<String> {
        match self.absent {}
    }
}

/// `XRPlaneSet`: [MDN](https://developer.mozilla.org/docs/Web/API/XRPlaneSet).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRPlaneSet`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRPlaneSet"))]
pub struct XrPlaneSet {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for XrPlaneSet {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrPlaneSet {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrPlaneSet {}

impl Handle for XrPlaneSet {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrPlaneSet {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRPlaneSet"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrPlaneSet {
    /// `XRPlaneSet.size`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRPlaneSet.size`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `XRPlaneSet.has`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRPlaneSet.has`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "has"))]
    pub fn has(&self, value: &XrPlane) -> bool {
        let _ = value;
        match self.absent {}
    }

    /// `XRPlaneSet.values`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRPlaneSet.values`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "values"))]
    pub fn values(&self) -> Vec<XrPlane> {
        match self.absent {}
    }
}

/// The enumeration `XRPlaneOrientation`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrPlaneOrientation {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "horizontal"))]
    Horizontal,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "vertical"))]
    Vertical,
}
