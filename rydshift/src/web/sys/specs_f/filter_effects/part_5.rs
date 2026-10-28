// What `filter-effects` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgfeConvolveMatrixElement {
    /// `SVGFEConvolveMatrixElement.in1`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "in1"))]
    pub fn in_1(&self) -> SvgAnimatedString {
        match self.absent {}
    }

    /// `SVGFEConvolveMatrixElement.orderX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "orderX"))]
    pub fn order_x(&self) -> SvgAnimatedInteger {
        match self.absent {}
    }

    /// `SVGFEConvolveMatrixElement.orderY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "orderY"))]
    pub fn order_y(&self) -> SvgAnimatedInteger {
        match self.absent {}
    }

    /// `SVGFEConvolveMatrixElement.kernelMatrix`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "kernelMatrix"))]
    pub fn kernel_matrix(&self) -> SvgAnimatedNumberList {
        match self.absent {}
    }

    /// `SVGFEConvolveMatrixElement.divisor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "divisor"))]
    pub fn divisor(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFEConvolveMatrixElement.bias`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "bias"))]
    pub fn bias(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFEConvolveMatrixElement.targetX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "targetX"))]
    pub fn target_x(&self) -> SvgAnimatedInteger {
        match self.absent {}
    }

    /// `SVGFEConvolveMatrixElement.targetY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "targetY"))]
    pub fn target_y(&self) -> SvgAnimatedInteger {
        match self.absent {}
    }

    /// `SVGFEConvolveMatrixElement.edgeMode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "edgeMode"))]
    pub fn edge_mode(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGFEConvolveMatrixElement.kernelUnitLengthX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "kernelUnitLengthX"))]
    pub fn kernel_unit_length_x(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }
}

impl SvgfeConvolveMatrixElement {
    /// `SVGFEConvolveMatrixElement.kernelUnitLengthY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "kernelUnitLengthY"))]
    pub fn kernel_unit_length_y(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFEConvolveMatrixElement.preserveAlpha`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "preserveAlpha"))]
    pub fn preserve_alpha(&self) -> SvgAnimatedBoolean {
        match self.absent {}
    }

    /// `SVGFEConvolveMatrixElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEConvolveMatrixElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEConvolveMatrixElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEConvolveMatrixElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEConvolveMatrixElement.result`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "result"))]
    pub fn result(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

impl SvgfeConvolveMatrixElement {
    /// `SVGFEConvolveMatrixElement.SVG_EDGEMODE_UNKNOWN`.
    pub const SVG_EDGEMODE_UNKNOWN: u16 = 0;

    /// `SVGFEConvolveMatrixElement.SVG_EDGEMODE_DUPLICATE`.
    pub const SVG_EDGEMODE_DUPLICATE: u16 = 1;

    /// `SVGFEConvolveMatrixElement.SVG_EDGEMODE_WRAP`.
    pub const SVG_EDGEMODE_WRAP: u16 = 2;

    /// `SVGFEConvolveMatrixElement.SVG_EDGEMODE_NONE`.
    pub const SVG_EDGEMODE_NONE: u16 = 3;
}

/// `SVGFEDiffuseLightingElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFEDiffuseLightingElement).
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "SVGFEDiffuseLightingElement")
)]
pub struct SvgfeDiffuseLightingElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeDiffuseLightingElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeDiffuseLightingElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeDiffuseLightingElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeDiffuseLightingElement {}

impl Handle for SvgfeDiffuseLightingElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeDiffuseLightingElement {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "SVGFEDiffuseLightingElement")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
