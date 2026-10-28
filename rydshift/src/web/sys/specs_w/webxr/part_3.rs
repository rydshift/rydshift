// What `webxr` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrFrame {
    /// `XRFrame.session`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.session`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "session"))]
    pub fn session(&self) -> XrSession {
        match self.absent {}
    }

    /// `XRFrame.getViewerPose`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.getViewerPose`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getViewerPose", throws))]
    pub fn get_viewer_pose(
        &self,
        reference_space: &XrReferenceSpace,
    ) -> Result<Option<XrViewerPose>, XrFrameGetViewerPoseError> {
        let _ = reference_space;
        match self.absent {}
    }

    /// `XRFrame.getPose`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.getPose`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getPose", throws))]
    pub fn get_pose(
        &self,
        space: &XrSpace,
        base_space: &XrSpace,
    ) -> Result<Option<XrPose>, XrFrameGetPoseError> {
        let _ = (space, base_space);
        match self.absent {}
    }
}

/// `XRSpace`: [MDN](https://developer.mozilla.org/docs/Web/API/XRSpace).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSpace`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRSpace"))]
pub struct XrSpace {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for XrSpace {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for XrSpace {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrSpace {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrSpace {}

impl Handle for XrSpace {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrSpace {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRSpace"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `XRReferenceSpace`: [MDN](https://developer.mozilla.org/docs/Web/API/XRReferenceSpace).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRReferenceSpace`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRReferenceSpace"))]
pub struct XrReferenceSpace {
    pub(in crate::web::sys) parent: XrSpace,
}

impl std::ops::Deref for XrReferenceSpace {
    type Target = XrSpace;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &XrSpace {
        &self.parent
    }
}

impl Clone for XrReferenceSpace {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrReferenceSpace {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrReferenceSpace {}

impl Handle for XrReferenceSpace {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrReferenceSpace {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRReferenceSpace"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrReferenceSpace {
    /// `XRReferenceSpace.getOffsetReferenceSpace`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRReferenceSpace.getOffsetReferenceSpace`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getOffsetReferenceSpace", throws)
    )]
    pub fn get_offset_reference_space(
        &self,
        origin_offset: &XrRigidTransform,
    ) -> Result<XrReferenceSpace, XrReferenceSpaceGetOffsetReferenceSpaceError> {
        let _ = origin_offset;
        match self.absent {}
    }

    /// `XRReferenceSpace.onreset`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRReferenceSpace.reset_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onreset"))]
    pub fn onreset(&self) -> JsValue {
        match self.absent {}
    }

    /// `XRReferenceSpace.onreset`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRReferenceSpace.reset_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onreset"))]
    pub fn set_onreset(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `XRBoundedReferenceSpace`: [MDN](https://developer.mozilla.org/docs/Web/API/XRBoundedReferenceSpace).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRBoundedReferenceSpace`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRBoundedReferenceSpace"))]
pub struct XrBoundedReferenceSpace {
    pub(in crate::web::sys) parent: XrReferenceSpace,
}

impl std::ops::Deref for XrBoundedReferenceSpace {
    type Target = XrReferenceSpace;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &XrReferenceSpace {
        &self.parent
    }
}

impl Clone for XrBoundedReferenceSpace {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrBoundedReferenceSpace {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrBoundedReferenceSpace {}

impl Handle for XrBoundedReferenceSpace {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrBoundedReferenceSpace {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRBoundedReferenceSpace"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
