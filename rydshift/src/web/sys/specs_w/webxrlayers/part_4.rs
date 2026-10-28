// What `webxrlayers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrCubeLayer {
    /// `XRCubeLayer.space`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCubeLayer.space`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "space"))]
    pub fn space(&self) -> XrSpace {
        match self.absent {}
    }

    /// `XRCubeLayer.space`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCubeLayer.space`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "space"))]
    pub fn set_space(&self, value: &XrSpace) {
        let _ = value;
        match self.absent {}
    }

    /// `XRCubeLayer.orientation`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCubeLayer.orientation`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "orientation"))]
    pub fn orientation(&self) -> DomPointReadOnly {
        match self.absent {}
    }

    /// `XRCubeLayer.orientation`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCubeLayer.orientation`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "orientation"))]
    pub fn set_orientation(&self, value: &DomPointReadOnly) {
        let _ = value;
        match self.absent {}
    }

    /// `XRCubeLayer.onredraw`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCubeLayer.redraw_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onredraw"))]
    pub fn onredraw(&self) -> JsValue {
        match self.absent {}
    }

    /// `XRCubeLayer.onredraw`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCubeLayer.redraw_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onredraw"))]
    pub fn set_onredraw(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `XRSubImage`: [MDN](https://developer.mozilla.org/docs/Web/API/XRSubImage).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSubImage`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRSubImage"))]
pub struct XrSubImage {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for XrSubImage {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrSubImage {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrSubImage {}

impl Handle for XrSubImage {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrSubImage {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRSubImage"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrSubImage {
    /// `XRSubImage.viewport`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSubImage.viewport`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "viewport"))]
    pub fn viewport(&self) -> XrViewport {
        match self.absent {}
    }
}

/// `XRWebGLSubImage`: [MDN](https://developer.mozilla.org/docs/Web/API/XRWebGLSubImage).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLSubImage`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRWebGLSubImage"))]
pub struct XrWebGlSubImage {
    pub(in crate::web::sys) parent: XrSubImage,
}

impl std::ops::Deref for XrWebGlSubImage {
    type Target = XrSubImage;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &XrSubImage {
        &self.parent
    }
}

impl Clone for XrWebGlSubImage {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrWebGlSubImage {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrWebGlSubImage {}

impl Handle for XrWebGlSubImage {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrWebGlSubImage {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRWebGLSubImage"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
