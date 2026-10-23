// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgRectElement {
    /// `SVGRectElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGRectElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGRectElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGRectElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGRectElement.rx`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "rx"))]
    pub fn rx(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGRectElement.ry`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ry"))]
    pub fn ry(&self) -> SvgAnimatedLength {
        match self.absent {}
    }
}

/// `SVGCircleElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGCircleElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGCircleElement"))]
pub struct SvgCircleElement {
    pub(in crate::sys) parent: SvgGeometryElement,
}

impl std::ops::Deref for SvgCircleElement {
    type Target = SvgGeometryElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgGeometryElement {
        &self.parent
    }
}

impl Clone for SvgCircleElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgCircleElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgCircleElement {}

impl Handle for SvgCircleElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgCircleElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGCircleElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgCircleElement {
    /// `SVGCircleElement.cx`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "cx"))]
    pub fn cx(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGCircleElement.cy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "cy"))]
    pub fn cy(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGCircleElement.r`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "r"))]
    pub fn r(&self) -> SvgAnimatedLength {
        match self.absent {}
    }
}

/// `SVGEllipseElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGEllipseElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGEllipseElement"))]
pub struct SvgEllipseElement {
    pub(in crate::sys) parent: SvgGeometryElement,
}

impl std::ops::Deref for SvgEllipseElement {
    type Target = SvgGeometryElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgGeometryElement {
        &self.parent
    }
}

impl Clone for SvgEllipseElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgEllipseElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgEllipseElement {}

impl Handle for SvgEllipseElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgEllipseElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGEllipseElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgEllipseElement {
    /// `SVGEllipseElement.cx`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "cx"))]
    pub fn cx(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGEllipseElement.cy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "cy"))]
    pub fn cy(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGEllipseElement.rx`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "rx"))]
    pub fn rx(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGEllipseElement.ry`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ry"))]
    pub fn ry(&self) -> SvgAnimatedLength {
        match self.absent {}
    }
}
