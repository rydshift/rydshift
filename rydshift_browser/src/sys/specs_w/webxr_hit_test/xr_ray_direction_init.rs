// What `webxr-hit-test` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `XRRayDirectionInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct XrRayDirectionInit {
    #[cfg_attr(rydshift, rydshift::web(member = "x"))]
    pub x: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "y"))]
    pub y: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "z"))]
    pub z: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "w"))]
    pub w: Option<f64>,
}

/// The enumeration `XRHitTestTrackableType`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrHitTestTrackableType {
    #[cfg_attr(rydshift, rydshift::web(value = "point"))]
    Point,
    #[cfg_attr(rydshift, rydshift::web(value = "plane"))]
    Plane,
    #[cfg_attr(rydshift, rydshift::web(value = "mesh"))]
    Mesh,
}
