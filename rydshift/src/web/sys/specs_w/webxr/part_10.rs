// What `webxr` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrDepthInformation {
    /// `XRDepthInformation.projectionMatrix`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRDepthInformation.projectionMatrix`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "projectionMatrix"))]
    pub fn projection_matrix(
        &self,
        feature: crate::web::sys::features::XrDepthInformationProjectionMatrix,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `XRDepthInformation.transform`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRDepthInformation.transform`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "transform"))]
    pub fn transform(
        &self,
        feature: crate::web::sys::features::XrDepthInformationTransform,
    ) -> XrRigidTransform {
        let _ = feature;
        match self.absent {}
    }
}

/// The enumeration `XRSessionMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrSessionMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "inline"))]
    Inline,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "immersive-vr"))]
    ImmersiveVr,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "immersive-ar"))]
    ImmersiveAr,
}

/// The dictionary `XRSessionInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct XrSessionInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "requiredFeatures"))]
    pub required_features: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "optionalFeatures"))]
    pub optional_features: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "depthSensing"))]
    pub depth_sensing: Option<XrDepthStateInit>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "domOverlay"))]
    pub dom_overlay: Option<Option<XrdomOverlayInit>>,
}

/// The enumeration `XRVisibilityState`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrVisibilityState {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "visible"))]
    Visible,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "visible-blurred"))]
    VisibleBlurred,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "hidden"))]
    Hidden,
}

/// The dictionary `XRRenderStateInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct XrRenderStateInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "depthNear"))]
    pub depth_near: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "depthFar"))]
    pub depth_far: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "passthroughFullyObscured"))]
    pub passthrough_fully_obscured: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "inlineVerticalFieldOfView"))]
    pub inline_vertical_field_of_view: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "baseLayer"))]
    pub base_layer: Option<Option<XrWebGlLayer>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "layers"))]
    pub layers: Option<Option<Vec<XrLayer>>>,
}

/// The enumeration `XRReferenceSpaceType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrReferenceSpaceType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "viewer"))]
    Viewer,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "local"))]
    Local,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "local-floor"))]
    LocalFloor,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bounded-floor"))]
    BoundedFloor,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unbounded"))]
    Unbounded,
}

/// The enumeration `XREye`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrEye {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "right"))]
    Right,
}

/// The enumeration `XRHandedness`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrHandedness {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "right"))]
    Right,
}

/// The enumeration `XRTargetRayMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrTargetRayMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "gaze"))]
    Gaze,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "tracked-pointer"))]
    TrackedPointer,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "screen"))]
    Screen,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "transient-pointer"))]
    TransientPointer,
}

/// The dictionary `XRWebGLLayerInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct XrWebGlLayerInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "antialias"))]
    pub antialias: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "depth"))]
    pub depth: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "stencil"))]
    pub stencil: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "alpha"))]
    pub alpha: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "ignoreDepthValues"))]
    pub ignore_depth_values: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "framebufferScaleFactor"))]
    pub framebuffer_scale_factor: Option<f64>,
}

/// The dictionary `XRSessionEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct XrSessionEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "session"))]
    pub session: XrSession,
}

/// The dictionary `XRInputSourceEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct XrInputSourceEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "frame"))]
    pub frame: XrFrame,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "inputSource"))]
    pub input_source: XrInputSource,
}

/// The dictionary `XRInputSourcesChangeEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct XrInputSourcesChangeEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "session"))]
    pub session: XrSession,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "added"))]
    pub added: Vec<XrInputSource>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "removed"))]
    pub removed: Vec<XrInputSource>,
}
