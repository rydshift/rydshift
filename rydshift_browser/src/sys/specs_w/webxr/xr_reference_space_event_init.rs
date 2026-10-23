// What `webxr` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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

/// The dictionary `XRVisibilityMaskChangeEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct XrVisibilityMaskChangeEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "session"))]
    pub session: XrSession,
    #[cfg_attr(rydshift, rydshift::host(member = "eye"))]
    pub eye: XrEye,
    #[cfg_attr(rydshift, rydshift::host(member = "index"))]
    pub index: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "vertices"))]
    pub vertices: JsValue,
    #[cfg_attr(rydshift, rydshift::host(member = "indices"))]
    pub indices: JsValue,
}
