// What `webxrlayers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrEquirectLayer {
    /// `XREquirectLayer.space`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XREquirectLayer.space`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "space"))]
    pub fn space(&self) -> XrSpace {
        match self.absent {}
    }

    /// `XREquirectLayer.space`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XREquirectLayer.space`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "space"))]
    pub fn set_space(&self, value: &XrSpace) {
        let _ = value;
        match self.absent {}
    }

    /// `XREquirectLayer.transform`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XREquirectLayer.transform`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "transform"))]
    pub fn transform(&self) -> XrRigidTransform {
        match self.absent {}
    }

    /// `XREquirectLayer.transform`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XREquirectLayer.transform`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "transform"))]
    pub fn set_transform(&self, value: &XrRigidTransform) {
        let _ = value;
        match self.absent {}
    }

    /// `XREquirectLayer.radius`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XREquirectLayer.radius`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "radius"))]
    pub fn radius(&self) -> f32 {
        match self.absent {}
    }

    /// `XREquirectLayer.radius`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XREquirectLayer.radius`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "radius"))]
    pub fn set_radius(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `XREquirectLayer.centralHorizontalAngle`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XREquirectLayer.centralHorizontalAngle`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "centralHorizontalAngle"))]
    pub fn central_horizontal_angle(&self) -> f32 {
        match self.absent {}
    }

    /// `XREquirectLayer.centralHorizontalAngle`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XREquirectLayer.centralHorizontalAngle`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "centralHorizontalAngle"))]
    pub fn set_central_horizontal_angle(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `XREquirectLayer.upperVerticalAngle`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XREquirectLayer.upperVerticalAngle`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "upperVerticalAngle"))]
    pub fn upper_vertical_angle(&self) -> f32 {
        match self.absent {}
    }

    /// `XREquirectLayer.upperVerticalAngle`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XREquirectLayer.upperVerticalAngle`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "upperVerticalAngle"))]
    pub fn set_upper_vertical_angle(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }
}

impl XrEquirectLayer {
    /// `XREquirectLayer.lowerVerticalAngle`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XREquirectLayer.lowerVerticalAngle`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lowerVerticalAngle"))]
    pub fn lower_vertical_angle(&self) -> f32 {
        match self.absent {}
    }

    /// `XREquirectLayer.lowerVerticalAngle`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XREquirectLayer.lowerVerticalAngle`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "lowerVerticalAngle"))]
    pub fn set_lower_vertical_angle(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `XREquirectLayer.onredraw`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XREquirectLayer.redraw_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onredraw"))]
    pub fn onredraw(&self) -> JsValue {
        match self.absent {}
    }

    /// `XREquirectLayer.onredraw`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XREquirectLayer.redraw_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onredraw"))]
    pub fn set_onredraw(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `XRCubeLayer`: [MDN](https://developer.mozilla.org/docs/Web/API/XRCubeLayer).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRCubeLayer`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRCubeLayer"))]
pub struct XrCubeLayer {
    pub(in crate::web::sys) parent: XrCompositionLayer,
}

impl std::ops::Deref for XrCubeLayer {
    type Target = XrCompositionLayer;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &XrCompositionLayer {
        &self.parent
    }
}

impl Clone for XrCubeLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrCubeLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrCubeLayer {}

impl Handle for XrCubeLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrCubeLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRCubeLayer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
