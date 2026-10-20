// What `webxr` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.xr`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.xr`).
    #[cfg_attr(rydshift, rydshift::host(getter = "xr"))]
    pub fn xr(&self, feature: crate::features::NavigatorXr) -> XrSystem {
        let _ = feature;
        match self.absent {}
    }
}

/// The enumeration `XRSessionMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrSessionMode {
    #[cfg_attr(rydshift, rydshift::host(value = "inline"))]
    Inline,
    #[cfg_attr(rydshift, rydshift::host(value = "immersive-vr"))]
    ImmersiveVr,
    #[cfg_attr(rydshift, rydshift::host(value = "immersive-ar"))]
    ImmersiveAr,
}

/// The dictionary `XRSessionInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct XrSessionInit {
    #[cfg_attr(rydshift, rydshift::host(member = "requiredFeatures"))]
    pub required_features: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "optionalFeatures"))]
    pub optional_features: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "domOverlay"))]
    pub dom_overlay: Option<Option<XrdomOverlayInit>>,
    #[cfg_attr(rydshift, rydshift::host(member = "depthSensing"))]
    pub depth_sensing: Option<XrDepthStateInit>,
}

/// The enumeration `XRVisibilityState`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrVisibilityState {
    #[cfg_attr(rydshift, rydshift::host(value = "visible"))]
    Visible,
    #[cfg_attr(rydshift, rydshift::host(value = "visible-blurred"))]
    VisibleBlurred,
    #[cfg_attr(rydshift, rydshift::host(value = "hidden"))]
    Hidden,
}

/// The dictionary `XRRenderStateInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct XrRenderStateInit {
    #[cfg_attr(rydshift, rydshift::host(member = "depthNear"))]
    pub depth_near: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "depthFar"))]
    pub depth_far: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "passthroughFullyObscured"))]
    pub passthrough_fully_obscured: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "inlineVerticalFieldOfView"))]
    pub inline_vertical_field_of_view: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "baseLayer"))]
    pub base_layer: Option<Option<XrWebGlLayer>>,
    #[cfg_attr(rydshift, rydshift::host(member = "layers"))]
    pub layers: Option<Option<Vec<XrLayer>>>,
}

/// The enumeration `XRReferenceSpaceType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrReferenceSpaceType {
    #[cfg_attr(rydshift, rydshift::host(value = "viewer"))]
    Viewer,
    #[cfg_attr(rydshift, rydshift::host(value = "local"))]
    Local,
    #[cfg_attr(rydshift, rydshift::host(value = "local-floor"))]
    LocalFloor,
    #[cfg_attr(rydshift, rydshift::host(value = "bounded-floor"))]
    BoundedFloor,
    #[cfg_attr(rydshift, rydshift::host(value = "unbounded"))]
    Unbounded,
}

/// The enumeration `XREye`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrEye {
    #[cfg_attr(rydshift, rydshift::host(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift::host(value = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift::host(value = "right"))]
    Right,
}

/// The enumeration `XRHandedness`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrHandedness {
    #[cfg_attr(rydshift, rydshift::host(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift::host(value = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift::host(value = "right"))]
    Right,
}

/// The enumeration `XRTargetRayMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrTargetRayMode {
    #[cfg_attr(rydshift, rydshift::host(value = "gaze"))]
    Gaze,
    #[cfg_attr(rydshift, rydshift::host(value = "tracked-pointer"))]
    TrackedPointer,
    #[cfg_attr(rydshift, rydshift::host(value = "screen"))]
    Screen,
    #[cfg_attr(rydshift, rydshift::host(value = "transient-pointer"))]
    TransientPointer,
}

/// The dictionary `XRWebGLLayerInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct XrWebGlLayerInit {
    #[cfg_attr(rydshift, rydshift::host(member = "antialias"))]
    pub antialias: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "depth"))]
    pub depth: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "stencil"))]
    pub stencil: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "alpha"))]
    pub alpha: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "ignoreDepthValues"))]
    pub ignore_depth_values: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "framebufferScaleFactor"))]
    pub framebuffer_scale_factor: Option<f64>,
}

/// The dictionary `XRSessionEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct XrSessionEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "session"))]
    pub session: XrSession,
}

/// The dictionary `XRInputSourceEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct XrInputSourceEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "frame"))]
    pub frame: XrFrame,
    #[cfg_attr(rydshift, rydshift::host(member = "inputSource"))]
    pub input_source: XrInputSource,
}

/// The dictionary `XRInputSourcesChangeEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct XrInputSourcesChangeEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "session"))]
    pub session: XrSession,
    #[cfg_attr(rydshift, rydshift::host(member = "added"))]
    pub added: Vec<XrInputSource>,
    #[cfg_attr(rydshift, rydshift::host(member = "removed"))]
    pub removed: Vec<XrInputSource>,
}

/// The dictionary `XRReferenceSpaceEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct XrReferenceSpaceEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "referenceSpace"))]
    pub reference_space: XrReferenceSpace,
    #[cfg_attr(rydshift, rydshift::host(member = "transform"))]
    pub transform: Option<Option<XrRigidTransform>>,
}
