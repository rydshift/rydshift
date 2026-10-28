// What `webxrlayers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `XRCylinderLayer`: [MDN](https://developer.mozilla.org/docs/Web/API/XRCylinderLayer).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRCylinderLayer`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRCylinderLayer"))]
pub struct XrCylinderLayer {
    pub(in crate::web::sys) parent: XrCompositionLayer,
}

impl std::ops::Deref for XrCylinderLayer {
    type Target = XrCompositionLayer;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &XrCompositionLayer {
        &self.parent
    }
}

impl Clone for XrCylinderLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrCylinderLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrCylinderLayer {}

impl Handle for XrCylinderLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrCylinderLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRCylinderLayer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrCylinderLayer {
    /// `XRCylinderLayer.space`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCylinderLayer.space`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "space"))]
    pub fn space(&self) -> XrSpace {
        match self.absent {}
    }

    /// `XRCylinderLayer.space`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCylinderLayer.space`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "space"))]
    pub fn set_space(&self, value: &XrSpace) {
        let _ = value;
        match self.absent {}
    }

    /// `XRCylinderLayer.transform`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCylinderLayer.transform`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "transform"))]
    pub fn transform(&self) -> XrRigidTransform {
        match self.absent {}
    }

    /// `XRCylinderLayer.transform`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCylinderLayer.transform`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "transform"))]
    pub fn set_transform(&self, value: &XrRigidTransform) {
        let _ = value;
        match self.absent {}
    }

    /// `XRCylinderLayer.radius`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCylinderLayer.radius`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "radius"))]
    pub fn radius(&self) -> f32 {
        match self.absent {}
    }

    /// `XRCylinderLayer.radius`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCylinderLayer.radius`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "radius"))]
    pub fn set_radius(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `XRCylinderLayer.centralAngle`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCylinderLayer.centralAngle`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "centralAngle"))]
    pub fn central_angle(&self) -> f32 {
        match self.absent {}
    }

    /// `XRCylinderLayer.centralAngle`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCylinderLayer.centralAngle`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "centralAngle"))]
    pub fn set_central_angle(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `XRCylinderLayer.aspectRatio`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCylinderLayer.aspectRatio`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "aspectRatio"))]
    pub fn aspect_ratio(&self) -> f32 {
        match self.absent {}
    }

    /// `XRCylinderLayer.aspectRatio`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCylinderLayer.aspectRatio`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "aspectRatio"))]
    pub fn set_aspect_ratio(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }
}

impl XrCylinderLayer {
    /// `XRCylinderLayer.onredraw`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCylinderLayer.redraw_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onredraw"))]
    pub fn onredraw(&self) -> JsValue {
        match self.absent {}
    }

    /// `XRCylinderLayer.onredraw`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCylinderLayer.redraw_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onredraw"))]
    pub fn set_onredraw(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `XREquirectLayer`: [MDN](https://developer.mozilla.org/docs/Web/API/XREquirectLayer).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XREquirectLayer`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XREquirectLayer"))]
pub struct XrEquirectLayer {
    pub(in crate::web::sys) parent: XrCompositionLayer,
}

impl std::ops::Deref for XrEquirectLayer {
    type Target = XrCompositionLayer;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &XrCompositionLayer {
        &self.parent
    }
}

impl Clone for XrEquirectLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrEquirectLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrEquirectLayer {}

impl Handle for XrEquirectLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrEquirectLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XREquirectLayer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
