// What `webxr` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrBoundedReferenceSpace {
    /// `XRBoundedReferenceSpace.boundsGeometry`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRBoundedReferenceSpace.boundsGeometry`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "boundsGeometry"))]
    pub fn bounds_geometry(&self) -> Vec<DomPointReadOnly> {
        match self.absent {}
    }
}

/// `XRView`: [MDN](https://developer.mozilla.org/docs/Web/API/XRView).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRView`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRView"))]
pub struct XrView {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for XrView {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrView {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrView {}

impl Handle for XrView {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrView {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRView"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrView {
    /// `XRView.eye`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRView.eye`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "eye"))]
    pub fn eye(&self) -> XrEye {
        match self.absent {}
    }

    /// `XRView.index`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRView.index`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "index"))]
    pub fn index(&self, feature: crate::web::sys::features::XrViewIndex) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `XRView.recommendedViewportScale`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRView.recommendedViewportScale`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "recommendedViewportScale"))]
    pub fn recommended_viewport_scale(
        &self,
        feature: crate::web::sys::features::XrViewRecommendedViewportScale,
    ) -> Option<f64> {
        let _ = feature;
        match self.absent {}
    }

    /// `XRView.requestViewportScale`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRView.requestViewportScale`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "requestViewportScale"))]
    pub fn request_viewport_scale(
        &self,
        feature: crate::web::sys::features::XrViewRequestViewportScale,
        scale: Option<f64>,
    ) {
        let _ = (feature, scale);
        match self.absent {}
    }

    /// `XRView.projectionMatrix`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRView.projectionMatrix`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "projectionMatrix"))]
    pub fn projection_matrix(&self) -> JsValue {
        match self.absent {}
    }

    /// `XRView.transform`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRView.transform`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "transform"))]
    pub fn transform(&self) -> XrRigidTransform {
        match self.absent {}
    }
}

/// `XRViewport`: [MDN](https://developer.mozilla.org/docs/Web/API/XRViewport).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRViewport`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRViewport"))]
pub struct XrViewport {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for XrViewport {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrViewport {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrViewport {}

impl Handle for XrViewport {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrViewport {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRViewport"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrViewport {
    /// `XRViewport.x`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRViewport.x`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> i32 {
        match self.absent {}
    }

    /// `XRViewport.y`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRViewport.y`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> i32 {
        match self.absent {}
    }

    /// `XRViewport.width`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRViewport.width`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> i32 {
        match self.absent {}
    }

    /// `XRViewport.height`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRViewport.height`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> i32 {
        match self.absent {}
    }
}

/// `XRRigidTransform`: [MDN](https://developer.mozilla.org/docs/Web/API/XRRigidTransform).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRRigidTransform`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRRigidTransform"))]
pub struct XrRigidTransform {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for XrRigidTransform {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrRigidTransform {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrRigidTransform {}

impl Handle for XrRigidTransform {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrRigidTransform {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRRigidTransform"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
