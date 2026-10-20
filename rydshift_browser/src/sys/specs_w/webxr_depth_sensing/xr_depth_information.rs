// What `webxr-depth-sensing` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `XRDepthInformation`: [MDN](https://developer.mozilla.org/docs/Web/API/XRDepthInformation).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRDepthInformation`).
#[cfg_attr(rydshift, rydshift::host(interface = "XRDepthInformation"))]
pub struct XrDepthInformation {
    pub(in crate::sys) absent: Absent,
}

impl Clone for XrDepthInformation {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrDepthInformation {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrDepthInformation {}

impl Handle for XrDepthInformation {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrDepthInformation {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "XRDepthInformation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrDepthInformation {
    /// `XRDepthInformation.width`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRDepthInformation.width`).
    #[cfg_attr(rydshift, rydshift::host(getter = "width"))]
    pub fn width(&self) -> u32 {
        match self.absent {}
    }

    /// `XRDepthInformation.height`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRDepthInformation.height`).
    #[cfg_attr(rydshift, rydshift::host(getter = "height"))]
    pub fn height(&self) -> u32 {
        match self.absent {}
    }

    /// `XRDepthInformation.normDepthBufferFromNormView`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRDepthInformation.normDepthBufferFromNormView`).
    #[cfg_attr(rydshift, rydshift::host(getter = "normDepthBufferFromNormView"))]
    pub fn norm_depth_buffer_from_norm_view(&self) -> XrRigidTransform {
        match self.absent {}
    }

    /// `XRDepthInformation.rawValueToMeters`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRDepthInformation.rawValueToMeters`).
    #[cfg_attr(rydshift, rydshift::host(getter = "rawValueToMeters"))]
    pub fn raw_value_to_meters(&self) -> f32 {
        match self.absent {}
    }
}

/// `XRCPUDepthInformation`: [MDN](https://developer.mozilla.org/docs/Web/API/XRCPUDepthInformation).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRCPUDepthInformation`).
#[cfg_attr(rydshift, rydshift::host(interface = "XRCPUDepthInformation"))]
pub struct XrcpuDepthInformation {
    pub(in crate::sys) parent: XrDepthInformation,
}

impl std::ops::Deref for XrcpuDepthInformation {
    type Target = XrDepthInformation;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &XrDepthInformation {
        &self.parent
    }
}

impl Clone for XrcpuDepthInformation {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrcpuDepthInformation {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrcpuDepthInformation {}

impl Handle for XrcpuDepthInformation {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrcpuDepthInformation {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "XRCPUDepthInformation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrcpuDepthInformation {
    /// `XRCPUDepthInformation.data`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCPUDepthInformation.data`).
    #[cfg_attr(rydshift, rydshift::host(getter = "data"))]
    pub fn data(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `XRCPUDepthInformation.getDepthInMeters`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCPUDepthInformation.getDepthInMeters`).
    #[cfg_attr(rydshift, rydshift::host(method = "getDepthInMeters"))]
    pub fn get_depth_in_meters(&self, x: f32, y: f32) -> f32 {
        let _ = (x, y);
        match self.absent {}
    }
}

/// `XRWebGLDepthInformation`: [MDN](https://developer.mozilla.org/docs/Web/API/XRWebGLDepthInformation).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLDepthInformation`).
#[cfg_attr(rydshift, rydshift::host(interface = "XRWebGLDepthInformation"))]
pub struct XrWebGlDepthInformation {
    pub(in crate::sys) parent: XrDepthInformation,
}

impl std::ops::Deref for XrWebGlDepthInformation {
    type Target = XrDepthInformation;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &XrDepthInformation {
        &self.parent
    }
}

impl Clone for XrWebGlDepthInformation {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrWebGlDepthInformation {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrWebGlDepthInformation {}

impl Handle for XrWebGlDepthInformation {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrWebGlDepthInformation {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "XRWebGLDepthInformation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrWebGlDepthInformation {
    /// `XRWebGLDepthInformation.texture`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLDepthInformation.texture`).
    #[cfg_attr(rydshift, rydshift::host(getter = "texture"))]
    pub fn texture(&self) -> WebGlTexture {
        match self.absent {}
    }
}
