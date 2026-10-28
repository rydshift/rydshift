// What `image-capture` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `ConstrainPoint2DParameters`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ConstrainPoint2DParameters {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "exact"))]
    pub exact: Option<Vec<Point2D>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "ideal"))]
    pub ideal: Option<Vec<Point2D>>,
}
