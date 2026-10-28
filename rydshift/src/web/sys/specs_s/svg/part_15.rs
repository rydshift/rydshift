// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgRectElement {
    /// `SVGRectElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGRectElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGRectElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGRectElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGRectElement.rx`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rx"))]
    pub fn rx(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGRectElement.ry`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ry"))]
    pub fn ry(&self) -> SvgAnimatedLength {
        match self.absent {}
    }
}

/// `SVGCircleElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGCircleElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGCircleElement"))]
pub struct SvgCircleElement {
    pub(in crate::web::sys) parent: SvgGeometryElement,
}

impl std::ops::Deref for SvgCircleElement {
    type Target = SvgGeometryElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgGeometryElement {
        &self.parent
    }
}

impl Clone for SvgCircleElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgCircleElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgCircleElement {}

impl Handle for SvgCircleElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgCircleElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGCircleElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgCircleElement {
    /// `SVGCircleElement.cx`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cx"))]
    pub fn cx(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGCircleElement.cy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cy"))]
    pub fn cy(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGCircleElement.r`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "r"))]
    pub fn r(&self) -> SvgAnimatedLength {
        match self.absent {}
    }
}

/// `SVGEllipseElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGEllipseElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGEllipseElement"))]
pub struct SvgEllipseElement {
    pub(in crate::web::sys) parent: SvgGeometryElement,
}

impl std::ops::Deref for SvgEllipseElement {
    type Target = SvgGeometryElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgGeometryElement {
        &self.parent
    }
}

impl Clone for SvgEllipseElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgEllipseElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgEllipseElement {}

impl Handle for SvgEllipseElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgEllipseElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGEllipseElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgEllipseElement {
    /// `SVGEllipseElement.cx`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cx"))]
    pub fn cx(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGEllipseElement.cy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cy"))]
    pub fn cy(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGEllipseElement.rx`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rx"))]
    pub fn rx(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGEllipseElement.ry`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ry"))]
    pub fn ry(&self) -> SvgAnimatedLength {
        match self.absent {}
    }
}
