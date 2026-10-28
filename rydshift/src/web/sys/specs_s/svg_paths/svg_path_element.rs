// What `svg-paths` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGPathElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGPathElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGPathElement"))]
pub struct SvgPathElement {
    pub(in crate::web::sys) parent: SvgGeometryElement,
}

impl std::ops::Deref for SvgPathElement {
    type Target = SvgGeometryElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgGeometryElement {
        &self.parent
    }
}

impl Clone for SvgPathElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgPathElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgPathElement {}

impl Handle for SvgPathElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgPathElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGPathElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgPathElement {
    /// `SVGPathElement.pathLength`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pathLength"))]
    pub fn path_length(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGPathElement.getTotalLength`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getTotalLength"))]
    pub fn get_total_length(&self) -> f32 {
        match self.absent {}
    }

    /// `SVGPathElement.getPointAtLength`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getPointAtLength"))]
    pub fn get_point_at_length(&self, distance: f32) -> DomPoint {
        let _ = distance;
        match self.absent {}
    }
}
