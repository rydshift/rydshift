// What `filter-effects` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgfeMorphologyElement {
    /// `SVGFEMorphologyElement.in1`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "in1"))]
    pub fn in_1(&self) -> SvgAnimatedString {
        match self.absent {}
    }

    /// `SVGFEMorphologyElement.operator`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "operator"))]
    pub fn operator(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGFEMorphologyElement.radiusX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "radiusX"))]
    pub fn radius_x(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFEMorphologyElement.radiusY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "radiusY"))]
    pub fn radius_y(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFEMorphologyElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEMorphologyElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEMorphologyElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEMorphologyElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEMorphologyElement.result`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "result"))]
    pub fn result(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

impl SvgfeMorphologyElement {
    /// `SVGFEMorphologyElement.SVG_MORPHOLOGY_OPERATOR_UNKNOWN`.
    pub const SVG_MORPHOLOGY_OPERATOR_UNKNOWN: u16 = 0;

    /// `SVGFEMorphologyElement.SVG_MORPHOLOGY_OPERATOR_ERODE`.
    pub const SVG_MORPHOLOGY_OPERATOR_ERODE: u16 = 1;

    /// `SVGFEMorphologyElement.SVG_MORPHOLOGY_OPERATOR_DILATE`.
    pub const SVG_MORPHOLOGY_OPERATOR_DILATE: u16 = 2;
}

/// `SVGFEOffsetElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFEOffsetElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGFEOffsetElement"))]
pub struct SvgfeOffsetElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeOffsetElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeOffsetElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeOffsetElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeOffsetElement {}

impl Handle for SvgfeOffsetElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeOffsetElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGFEOffsetElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgfeOffsetElement {
    /// `SVGFEOffsetElement.in1`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "in1"))]
    pub fn in_1(&self) -> SvgAnimatedString {
        match self.absent {}
    }

    /// `SVGFEOffsetElement.dx`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "dx"))]
    pub fn dx(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFEOffsetElement.dy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "dy"))]
    pub fn dy(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFEOffsetElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEOffsetElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEOffsetElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEOffsetElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEOffsetElement.result`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "result"))]
    pub fn result(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}
