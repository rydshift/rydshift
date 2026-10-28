// What `webxr` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrRigidTransform {
    /// `new XRRigidTransform(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRigidTransform.XRRigidTransform`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "XRRigidTransform", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::XrRigidTransform,
    ) -> Result<XrRigidTransform, XrRigidTransformConstructorError> {
        let _ = feature;
        match scope.absent {}
    }

    /// `new XRRigidTransform(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRigidTransform.XRRigidTransform`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "XRRigidTransform", throws))]
    pub fn new_with_position(
        scope: &Window,
        feature: crate::web::sys::features::XrRigidTransform,
        position: &DomPointInit,
    ) -> Result<XrRigidTransform, XrRigidTransformConstructorError> {
        let _ = (feature, position);
        match scope.absent {}
    }

    /// `new XRRigidTransform(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRigidTransform.XRRigidTransform`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "XRRigidTransform", throws))]
    pub fn new_with_position_and_orientation(
        scope: &Window,
        feature: crate::web::sys::features::XrRigidTransform,
        position: &DomPointInit,
        orientation: &DomPointInit,
    ) -> Result<XrRigidTransform, XrRigidTransformConstructorError> {
        let _ = (feature, position, orientation);
        match scope.absent {}
    }

    /// `XRRigidTransform.position`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRigidTransform.position`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "position"))]
    pub fn position(&self) -> DomPointReadOnly {
        match self.absent {}
    }

    /// `XRRigidTransform.orientation`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRigidTransform.orientation`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "orientation"))]
    pub fn orientation(&self) -> DomPointReadOnly {
        match self.absent {}
    }

    /// `XRRigidTransform.matrix`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRigidTransform.matrix`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "matrix"))]
    pub fn matrix(&self) -> JsValue {
        match self.absent {}
    }

    /// `XRRigidTransform.inverse`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRigidTransform.inverse`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "inverse"))]
    pub fn inverse(&self) -> XrRigidTransform {
        match self.absent {}
    }
}

/// `XRPose`: [MDN](https://developer.mozilla.org/docs/Web/API/XRPose).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRPose`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRPose"))]
pub struct XrPose {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for XrPose {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrPose {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrPose {}

impl Handle for XrPose {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrPose {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRPose"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrPose {
    /// `XRPose.transform`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRPose.transform`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "transform"))]
    pub fn transform(&self) -> XrRigidTransform {
        match self.absent {}
    }

    /// `XRPose.emulatedPosition`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRPose.emulatedPosition`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "emulatedPosition"))]
    pub fn emulated_position(&self) -> bool {
        match self.absent {}
    }
}

/// `XRViewerPose`: [MDN](https://developer.mozilla.org/docs/Web/API/XRViewerPose).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRViewerPose`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRViewerPose"))]
pub struct XrViewerPose {
    pub(in crate::web::sys) parent: XrPose,
}

impl std::ops::Deref for XrViewerPose {
    type Target = XrPose;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &XrPose {
        &self.parent
    }
}

impl Clone for XrViewerPose {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrViewerPose {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrViewerPose {}

impl Handle for XrViewerPose {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrViewerPose {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRViewerPose"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrViewerPose {
    /// `XRViewerPose.views`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRViewerPose.views`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "views"))]
    pub fn views(&self) -> Vec<XrView> {
        match self.absent {}
    }
}
