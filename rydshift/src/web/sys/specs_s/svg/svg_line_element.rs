// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGLineElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGLineElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGLineElement"))]
pub struct SvgLineElement {
    pub(in crate::web::sys) parent: SvgGeometryElement,
}

impl std::ops::Deref for SvgLineElement {
    type Target = SvgGeometryElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgGeometryElement {
        &self.parent
    }
}

impl Clone for SvgLineElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgLineElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgLineElement {}

impl Handle for SvgLineElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgLineElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGLineElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgLineElement {
    /// `SVGLineElement.x1`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x1"))]
    pub fn x_1(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGLineElement.y1`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y1"))]
    pub fn y_1(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGLineElement.x2`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x2"))]
    pub fn x_2(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGLineElement.y2`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y2"))]
    pub fn y_2(&self) -> SvgAnimatedLength {
        match self.absent {}
    }
}

/// `SVGPointList`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGPointList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGPointList"))]
pub struct SvgPointList {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SvgPointList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgPointList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgPointList {}

impl Handle for SvgPointList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgPointList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGPointList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgPointList {
    /// `SVGPointList.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `SVGPointList.numberOfItems`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "numberOfItems"))]
    pub fn number_of_items(&self) -> u32 {
        match self.absent {}
    }

    /// `SVGPointList.clear`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clear", throws))]
    pub fn clear(&self) -> Result<(), JsError> {
        match self.absent {}
    }
}

/// `SVGPolylineElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGPolylineElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGPolylineElement"))]
pub struct SvgPolylineElement {
    pub(in crate::web::sys) parent: SvgGeometryElement,
}

impl std::ops::Deref for SvgPolylineElement {
    type Target = SvgGeometryElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgGeometryElement {
        &self.parent
    }
}

impl Clone for SvgPolylineElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgPolylineElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgPolylineElement {}

impl Handle for SvgPolylineElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgPolylineElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGPolylineElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgPolylineElement {
    /// `SVGPolylineElement.points`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "points"))]
    pub fn points(&self) -> SvgPointList {
        match self.absent {}
    }

    /// `SVGPolylineElement.animatedPoints`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "animatedPoints"))]
    pub fn animated_points(&self) -> SvgPointList {
        match self.absent {}
    }
}
