// What `webxr-hit-test` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `XRHitTestOptionsInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct XrHitTestOptionsInit {
    #[cfg_attr(rydshift, rydshift::host(member = "space"))]
    pub space: XrSpace,
    #[cfg_attr(rydshift, rydshift::host(member = "entityTypes"))]
    pub entity_types: Option<Vec<XrHitTestTrackableType>>,
    #[cfg_attr(rydshift, rydshift::host(member = "offsetRay"))]
    pub offset_ray: Option<XrRay>,
}

/// The dictionary `XRTransientInputHitTestOptionsInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct XrTransientInputHitTestOptionsInit {
    #[cfg_attr(rydshift, rydshift::host(member = "profile"))]
    pub profile: String,
    #[cfg_attr(rydshift, rydshift::host(member = "entityTypes"))]
    pub entity_types: Option<Vec<XrHitTestTrackableType>>,
    #[cfg_attr(rydshift, rydshift::host(member = "offsetRay"))]
    pub offset_ray: Option<XrRay>,
}

/// The enumeration `XRHitTestTrackableType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrHitTestTrackableType {
    #[cfg_attr(rydshift, rydshift::host(value = "point"))]
    Point,
    #[cfg_attr(rydshift, rydshift::host(value = "plane"))]
    Plane,
    #[cfg_attr(rydshift, rydshift::host(value = "mesh"))]
    Mesh,
}
