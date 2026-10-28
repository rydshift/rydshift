// What `webxr` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `XRReferenceSpaceEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct XrReferenceSpaceEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "referenceSpace"))]
    pub reference_space: XrReferenceSpace,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "transform"))]
    pub transform: Option<Option<XrRigidTransform>>,
}

/// The dictionary `XRVisibilityMaskChangeEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct XrVisibilityMaskChangeEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "session"))]
    pub session: XrSession,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "eye"))]
    pub eye: XrEye,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "index"))]
    pub index: u32,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "vertices"))]
    pub vertices: JsValue,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "indices"))]
    pub indices: JsValue,
}
