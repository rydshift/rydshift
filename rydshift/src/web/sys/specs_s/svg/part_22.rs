// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgLinearGradientElement {
    /// `SVGLinearGradientElement.x1`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x1"))]
    pub fn x_1(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGLinearGradientElement.y1`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y1"))]
    pub fn y_1(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGLinearGradientElement.x2`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x2"))]
    pub fn x_2(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGLinearGradientElement.y2`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y2"))]
    pub fn y_2(&self) -> SvgAnimatedLength {
        match self.absent {}
    }
}

/// `SVGRadialGradientElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGRadialGradientElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGRadialGradientElement"))]
pub struct SvgRadialGradientElement {
    pub(in crate::web::sys) parent: SvgGradientElement,
}

impl std::ops::Deref for SvgRadialGradientElement {
    type Target = SvgGradientElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgGradientElement {
        &self.parent
    }
}

impl Clone for SvgRadialGradientElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgRadialGradientElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgRadialGradientElement {}

impl Handle for SvgRadialGradientElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgRadialGradientElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGRadialGradientElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgRadialGradientElement {
    /// `SVGRadialGradientElement.cx`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cx"))]
    pub fn cx(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGRadialGradientElement.cy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cy"))]
    pub fn cy(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGRadialGradientElement.r`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "r"))]
    pub fn r(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGRadialGradientElement.fx`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fx"))]
    pub fn fx(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGRadialGradientElement.fy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fy"))]
    pub fn fy(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGRadialGradientElement.fr`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fr"))]
    pub fn fr(&self) -> SvgAnimatedLength {
        match self.absent {}
    }
}

/// `SVGStopElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGStopElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGStopElement"))]
pub struct SvgStopElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgStopElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgStopElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgStopElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgStopElement {}

impl Handle for SvgStopElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgStopElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGStopElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgStopElement {
    /// `SVGStopElement.offset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "offset"))]
    pub fn offset(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }
}
