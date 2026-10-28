// What `webxrlayers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrWebGlBinding {
    /// `XRWebGLBinding.createEquirectLayer`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createEquirectLayer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createEquirectLayer", throws))]
    pub fn create_equirect_layer_with_init(
        &self,
        feature: crate::web::sys::features::XrWebGlBindingCreateEquirectLayer,
        init: &XrEquirectLayerInit,
    ) -> Result<XrEquirectLayer, XrWebGlBindingCreateEquirectLayerError> {
        let _ = (feature, init);
        match self.absent {}
    }

    /// `XRWebGLBinding.createCubeLayer`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createCubeLayer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createCubeLayer", throws))]
    pub fn create_cube_layer(
        &self,
        feature: crate::web::sys::features::XrWebGlBindingCreateCubeLayer,
    ) -> Result<XrCubeLayer, XrWebGlBindingCreateCubeLayerError> {
        let _ = feature;
        match self.absent {}
    }

    /// `XRWebGLBinding.createCubeLayer`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createCubeLayer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createCubeLayer", throws))]
    pub fn create_cube_layer_with_init(
        &self,
        feature: crate::web::sys::features::XrWebGlBindingCreateCubeLayer,
        init: &XrCubeLayerInit,
    ) -> Result<XrCubeLayer, XrWebGlBindingCreateCubeLayerError> {
        let _ = (feature, init);
        match self.absent {}
    }

    /// `XRWebGLBinding.getSubImage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.getSubImage`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getSubImage", throws))]
    pub fn get_sub_image(
        &self,
        feature: crate::web::sys::features::XrWebGlBindingGetSubImage,
        layer: &XrCompositionLayer,
        frame: &XrFrame,
    ) -> Result<XrWebGlSubImage, XrWebGlBindingGetSubImageError> {
        let _ = (feature, layer, frame);
        match self.absent {}
    }

    /// `XRWebGLBinding.getSubImage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.getSubImage`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getSubImage", throws))]
    pub fn get_sub_image_with_eye(
        &self,
        feature: crate::web::sys::features::XrWebGlBindingGetSubImage,
        layer: &XrCompositionLayer,
        frame: &XrFrame,
        eye: XrEye,
    ) -> Result<XrWebGlSubImage, XrWebGlBindingGetSubImageError> {
        let _ = (feature, layer, frame, eye);
        match self.absent {}
    }

    /// `XRWebGLBinding.getViewSubImage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.getViewSubImage`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getViewSubImage", throws))]
    pub fn get_view_sub_image(
        &self,
        feature: crate::web::sys::features::XrWebGlBindingGetViewSubImage,
        layer: &XrProjectionLayer,
        view: &XrView,
    ) -> Result<XrWebGlSubImage, XrWebGlBindingGetViewSubImageError> {
        let _ = (feature, layer, view);
        match self.absent {}
    }
}

/// `XRLayerEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/XRLayerEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRLayerEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRLayerEvent"))]
pub struct XrLayerEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for XrLayerEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for XrLayerEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrLayerEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrLayerEvent {}

impl Handle for XrLayerEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrLayerEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRLayerEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrLayerEvent {
    /// `new XRLayerEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRLayerEvent.XRLayerEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "XRLayerEvent"))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::XrLayerEvent,
        type_: &str,
        event_init_dict: &XrLayerEventInit,
    ) -> XrLayerEvent {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `XRLayerEvent.layer`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRLayerEvent.layer`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "layer"))]
    pub fn layer(&self) -> XrLayer {
        match self.absent {}
    }
}

/// The enumeration `XRLayerLayout`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrLayerLayout {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "mono"))]
    Mono,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "stereo"))]
    Stereo,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "stereo-left-right"))]
    StereoLeftRight,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "stereo-top-bottom"))]
    StereoTopBottom,
}

/// The dictionary `XRProjectionLayerInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct XrProjectionLayerInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "textureType"))]
    pub texture_type: Option<XrTextureType>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "colorFormat"))]
    pub color_format: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "depthFormat"))]
    pub depth_format: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "scaleFactor"))]
    pub scale_factor: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "clearOnAccess"))]
    pub clear_on_access: Option<bool>,
}
