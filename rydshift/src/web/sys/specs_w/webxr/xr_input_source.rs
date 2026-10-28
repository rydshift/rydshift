// What `webxr` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `XRInputSource`: [MDN](https://developer.mozilla.org/docs/Web/API/XRInputSource).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSource`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRInputSource"))]
pub struct XrInputSource {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for XrInputSource {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrInputSource {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrInputSource {}

impl Handle for XrInputSource {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrInputSource {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRInputSource"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrInputSource {
    /// `XRInputSource.handedness`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSource.handedness`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "handedness"))]
    pub fn handedness(&self) -> XrHandedness {
        match self.absent {}
    }

    /// `XRInputSource.targetRayMode`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSource.targetRayMode`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "targetRayMode"))]
    pub fn target_ray_mode(&self) -> XrTargetRayMode {
        match self.absent {}
    }

    /// `XRInputSource.targetRaySpace`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSource.targetRaySpace`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "targetRaySpace"))]
    pub fn target_ray_space(&self) -> XrSpace {
        match self.absent {}
    }

    /// `XRInputSource.gripSpace`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSource.gripSpace`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "gripSpace"))]
    pub fn grip_space(&self) -> Option<XrSpace> {
        match self.absent {}
    }

    /// `XRInputSource.profiles`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSource.profiles`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "profiles"))]
    pub fn profiles(&self) -> Vec<String> {
        match self.absent {}
    }
}

/// `XRInputSourceArray`: [MDN](https://developer.mozilla.org/docs/Web/API/XRInputSourceArray).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSourceArray`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRInputSourceArray"))]
pub struct XrInputSourceArray {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for XrInputSourceArray {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrInputSourceArray {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrInputSourceArray {}

impl Handle for XrInputSourceArray {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrInputSourceArray {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRInputSourceArray"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrInputSourceArray {
    /// `XRInputSourceArray.values`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSourceArray.values`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "values"))]
    pub fn values(&self) -> Vec<XrInputSource> {
        match self.absent {}
    }

    /// `XRInputSourceArray.length`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSourceArray.length`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }
}

/// `XRLayer`: [MDN](https://developer.mozilla.org/docs/Web/API/XRLayer).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRLayer`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRLayer"))]
pub struct XrLayer {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for XrLayer {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for XrLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrLayer {}

impl Handle for XrLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRLayer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
