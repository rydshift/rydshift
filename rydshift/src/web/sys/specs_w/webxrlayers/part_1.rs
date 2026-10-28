// What `webxrlayers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrProjectionLayer {
    /// `XRProjectionLayer.textureWidth`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRProjectionLayer.textureWidth`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "textureWidth"))]
    pub fn texture_width(&self) -> u32 {
        match self.absent {}
    }

    /// `XRProjectionLayer.textureHeight`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRProjectionLayer.textureHeight`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "textureHeight"))]
    pub fn texture_height(&self) -> u32 {
        match self.absent {}
    }

    /// `XRProjectionLayer.textureArrayLength`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRProjectionLayer.textureArrayLength`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "textureArrayLength"))]
    pub fn texture_array_length(&self) -> u32 {
        match self.absent {}
    }

    /// `XRProjectionLayer.ignoreDepthValues`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRProjectionLayer.ignoreDepthValues`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ignoreDepthValues"))]
    pub fn ignore_depth_values(&self) -> bool {
        match self.absent {}
    }

    /// `XRProjectionLayer.fixedFoveation`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRProjectionLayer.fixedFoveation`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fixedFoveation"))]
    pub fn fixed_foveation(&self) -> Option<f32> {
        match self.absent {}
    }

    /// `XRProjectionLayer.fixedFoveation`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRProjectionLayer.fixedFoveation`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fixedFoveation"))]
    pub fn set_fixed_foveation(&self, value: Option<f32>) {
        let _ = value;
        match self.absent {}
    }

    /// `XRProjectionLayer.deltaPose`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRProjectionLayer.deltaPose`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "deltaPose"))]
    pub fn delta_pose(&self) -> Option<XrRigidTransform> {
        match self.absent {}
    }

    /// `XRProjectionLayer.deltaPose`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRProjectionLayer.deltaPose`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "deltaPose"))]
    pub fn set_delta_pose(&self, value: Option<&XrRigidTransform>) {
        let _ = value;
        match self.absent {}
    }
}

/// `XRQuadLayer`: [MDN](https://developer.mozilla.org/docs/Web/API/XRQuadLayer).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRQuadLayer`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRQuadLayer"))]
pub struct XrQuadLayer {
    pub(in crate::web::sys) parent: XrCompositionLayer,
}

impl std::ops::Deref for XrQuadLayer {
    type Target = XrCompositionLayer;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &XrCompositionLayer {
        &self.parent
    }
}

impl Clone for XrQuadLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrQuadLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrQuadLayer {}

impl Handle for XrQuadLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrQuadLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRQuadLayer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrQuadLayer {
    /// `XRQuadLayer.space`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRQuadLayer.space`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "space"))]
    pub fn space(&self) -> XrSpace {
        match self.absent {}
    }

    /// `XRQuadLayer.space`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRQuadLayer.space`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "space"))]
    pub fn set_space(&self, value: &XrSpace) {
        let _ = value;
        match self.absent {}
    }

    /// `XRQuadLayer.transform`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRQuadLayer.transform`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "transform"))]
    pub fn transform(&self) -> XrRigidTransform {
        match self.absent {}
    }

    /// `XRQuadLayer.transform`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRQuadLayer.transform`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "transform"))]
    pub fn set_transform(&self, value: &XrRigidTransform) {
        let _ = value;
        match self.absent {}
    }

    /// `XRQuadLayer.width`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRQuadLayer.width`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> f32 {
        match self.absent {}
    }

    /// `XRQuadLayer.width`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRQuadLayer.width`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "width"))]
    pub fn set_width(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `XRQuadLayer.height`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRQuadLayer.height`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> f32 {
        match self.absent {}
    }

    /// `XRQuadLayer.height`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRQuadLayer.height`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "height"))]
    pub fn set_height(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `XRQuadLayer.onredraw`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRQuadLayer.redraw_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onredraw"))]
    pub fn onredraw(&self) -> JsValue {
        match self.absent {}
    }

    /// `XRQuadLayer.onredraw`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRQuadLayer.redraw_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onredraw"))]
    pub fn set_onredraw(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
