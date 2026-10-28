// What `raw-camera-access` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `XRCamera`: [MDN](https://developer.mozilla.org/docs/Web/API/XRCamera).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRCamera`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRCamera"))]
pub struct XrCamera {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for XrCamera {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrCamera {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrCamera {}

impl Handle for XrCamera {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrCamera {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRCamera"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrCamera {
    /// `XRCamera.width`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCamera.width`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> u32 {
        match self.absent {}
    }

    /// `XRCamera.height`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCamera.height`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> u32 {
        match self.absent {}
    }
}

impl XrView {
    /// `XRView.camera`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRView.camera`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "camera"))]
    pub fn camera(&self, feature: crate::web::sys::features::XrViewCamera) -> Option<XrCamera> {
        let _ = feature;
        match self.absent {}
    }
}

impl XrWebGlBinding {
    /// `XRWebGLBinding.getCameraImage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.getCameraImage`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getCameraImage"))]
    pub fn get_camera_image(
        &self,
        feature: crate::web::sys::features::XrWebGlBindingGetCameraImage,
        camera: &XrCamera,
    ) -> Option<WebGlTexture> {
        let _ = (feature, camera);
        match self.absent {}
    }
}
