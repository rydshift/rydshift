// What `filter-effects` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgfeBlendElement {
    /// `SVGFEBlendElement.SVG_FEBLEND_MODE_UNKNOWN`.
    pub const SVG_FEBLEND_MODE_UNKNOWN: u16 = 0;

    /// `SVGFEBlendElement.SVG_FEBLEND_MODE_NORMAL`.
    pub const SVG_FEBLEND_MODE_NORMAL: u16 = 1;

    /// `SVGFEBlendElement.SVG_FEBLEND_MODE_MULTIPLY`.
    pub const SVG_FEBLEND_MODE_MULTIPLY: u16 = 2;

    /// `SVGFEBlendElement.SVG_FEBLEND_MODE_SCREEN`.
    pub const SVG_FEBLEND_MODE_SCREEN: u16 = 3;

    /// `SVGFEBlendElement.SVG_FEBLEND_MODE_DARKEN`.
    pub const SVG_FEBLEND_MODE_DARKEN: u16 = 4;

    /// `SVGFEBlendElement.SVG_FEBLEND_MODE_LIGHTEN`.
    pub const SVG_FEBLEND_MODE_LIGHTEN: u16 = 5;

    /// `SVGFEBlendElement.SVG_FEBLEND_MODE_OVERLAY`.
    pub const SVG_FEBLEND_MODE_OVERLAY: u16 = 6;

    /// `SVGFEBlendElement.SVG_FEBLEND_MODE_COLOR_DODGE`.
    pub const SVG_FEBLEND_MODE_COLOR_DODGE: u16 = 7;

    /// `SVGFEBlendElement.SVG_FEBLEND_MODE_COLOR_BURN`.
    pub const SVG_FEBLEND_MODE_COLOR_BURN: u16 = 8;

    /// `SVGFEBlendElement.SVG_FEBLEND_MODE_HARD_LIGHT`.
    pub const SVG_FEBLEND_MODE_HARD_LIGHT: u16 = 9;

    /// `SVGFEBlendElement.SVG_FEBLEND_MODE_SOFT_LIGHT`.
    pub const SVG_FEBLEND_MODE_SOFT_LIGHT: u16 = 10;

    /// `SVGFEBlendElement.SVG_FEBLEND_MODE_DIFFERENCE`.
    pub const SVG_FEBLEND_MODE_DIFFERENCE: u16 = 11;

    /// `SVGFEBlendElement.SVG_FEBLEND_MODE_EXCLUSION`.
    pub const SVG_FEBLEND_MODE_EXCLUSION: u16 = 12;

    /// `SVGFEBlendElement.SVG_FEBLEND_MODE_HUE`.
    pub const SVG_FEBLEND_MODE_HUE: u16 = 13;

    /// `SVGFEBlendElement.SVG_FEBLEND_MODE_SATURATION`.
    pub const SVG_FEBLEND_MODE_SATURATION: u16 = 14;

    /// `SVGFEBlendElement.SVG_FEBLEND_MODE_COLOR`.
    pub const SVG_FEBLEND_MODE_COLOR: u16 = 15;

    /// `SVGFEBlendElement.SVG_FEBLEND_MODE_LUMINOSITY`.
    pub const SVG_FEBLEND_MODE_LUMINOSITY: u16 = 16;
}

/// `SVGFEColorMatrixElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFEColorMatrixElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGFEColorMatrixElement"))]
pub struct SvgfeColorMatrixElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeColorMatrixElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeColorMatrixElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeColorMatrixElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeColorMatrixElement {}

impl Handle for SvgfeColorMatrixElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeColorMatrixElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGFEColorMatrixElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgfeColorMatrixElement {
    /// `SVGFEColorMatrixElement.in1`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "in1"))]
    pub fn in_1(&self) -> SvgAnimatedString {
        match self.absent {}
    }

    /// `SVGFEColorMatrixElement.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGFEColorMatrixElement.values`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "values"))]
    pub fn values(&self) -> SvgAnimatedNumberList {
        match self.absent {}
    }

    /// `SVGFEColorMatrixElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEColorMatrixElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEColorMatrixElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEColorMatrixElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEColorMatrixElement.result`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "result"))]
    pub fn result(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

impl SvgfeColorMatrixElement {
    /// `SVGFEColorMatrixElement.SVG_FECOLORMATRIX_TYPE_UNKNOWN`.
    pub const SVG_FECOLORMATRIX_TYPE_UNKNOWN: u16 = 0;

    /// `SVGFEColorMatrixElement.SVG_FECOLORMATRIX_TYPE_MATRIX`.
    pub const SVG_FECOLORMATRIX_TYPE_MATRIX: u16 = 1;

    /// `SVGFEColorMatrixElement.SVG_FECOLORMATRIX_TYPE_SATURATE`.
    pub const SVG_FECOLORMATRIX_TYPE_SATURATE: u16 = 2;

    /// `SVGFEColorMatrixElement.SVG_FECOLORMATRIX_TYPE_HUEROTATE`.
    pub const SVG_FECOLORMATRIX_TYPE_HUEROTATE: u16 = 3;

    /// `SVGFEColorMatrixElement.SVG_FECOLORMATRIX_TYPE_LUMINANCETOALPHA`.
    pub const SVG_FECOLORMATRIX_TYPE_LUMINANCETOALPHA: u16 = 4;
}
