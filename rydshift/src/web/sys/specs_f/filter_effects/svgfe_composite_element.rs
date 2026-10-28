// What `filter-effects` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGFECompositeElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFECompositeElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGFECompositeElement"))]
pub struct SvgfeCompositeElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeCompositeElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeCompositeElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeCompositeElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeCompositeElement {}

impl Handle for SvgfeCompositeElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeCompositeElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGFECompositeElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgfeCompositeElement {
    /// `SVGFECompositeElement.in1`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "in1"))]
    pub fn in_1(&self) -> SvgAnimatedString {
        match self.absent {}
    }

    /// `SVGFECompositeElement.in2`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "in2"))]
    pub fn in_2(&self) -> SvgAnimatedString {
        match self.absent {}
    }

    /// `SVGFECompositeElement.operator`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "operator"))]
    pub fn operator(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGFECompositeElement.k1`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "k1"))]
    pub fn k_1(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFECompositeElement.k2`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "k2"))]
    pub fn k_2(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFECompositeElement.k3`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "k3"))]
    pub fn k_3(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFECompositeElement.k4`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "k4"))]
    pub fn k_4(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFECompositeElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFECompositeElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFECompositeElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }
}

impl SvgfeCompositeElement {
    /// `SVGFECompositeElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFECompositeElement.result`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "result"))]
    pub fn result(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

impl SvgfeCompositeElement {
    /// `SVGFECompositeElement.SVG_FECOMPOSITE_OPERATOR_UNKNOWN`.
    pub const SVG_FECOMPOSITE_OPERATOR_UNKNOWN: u16 = 0;

    /// `SVGFECompositeElement.SVG_FECOMPOSITE_OPERATOR_OVER`.
    pub const SVG_FECOMPOSITE_OPERATOR_OVER: u16 = 1;

    /// `SVGFECompositeElement.SVG_FECOMPOSITE_OPERATOR_IN`.
    pub const SVG_FECOMPOSITE_OPERATOR_IN: u16 = 2;

    /// `SVGFECompositeElement.SVG_FECOMPOSITE_OPERATOR_OUT`.
    pub const SVG_FECOMPOSITE_OPERATOR_OUT: u16 = 3;

    /// `SVGFECompositeElement.SVG_FECOMPOSITE_OPERATOR_ATOP`.
    pub const SVG_FECOMPOSITE_OPERATOR_ATOP: u16 = 4;

    /// `SVGFECompositeElement.SVG_FECOMPOSITE_OPERATOR_XOR`.
    pub const SVG_FECOMPOSITE_OPERATOR_XOR: u16 = 5;

    /// `SVGFECompositeElement.SVG_FECOMPOSITE_OPERATOR_ARITHMETIC`.
    pub const SVG_FECOMPOSITE_OPERATOR_ARITHMETIC: u16 = 6;
}

/// `SVGFEConvolveMatrixElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFEConvolveMatrixElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGFEConvolveMatrixElement"))]
pub struct SvgfeConvolveMatrixElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeConvolveMatrixElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeConvolveMatrixElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeConvolveMatrixElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeConvolveMatrixElement {}

impl Handle for SvgfeConvolveMatrixElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeConvolveMatrixElement {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "SVGFEConvolveMatrixElement")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
