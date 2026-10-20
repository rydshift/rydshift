// What `filter-effects` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgfeTileElement {
    /// `SVGFETileElement.in1`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "in1"))]
    pub fn in_1(&self) -> SvgAnimatedString {
        match self.absent {}
    }

    /// `SVGFETileElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFETileElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFETileElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFETileElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFETileElement.result`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "result"))]
    pub fn result(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

/// `SVGFETurbulenceElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFETurbulenceElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGFETurbulenceElement"))]
pub struct SvgfeTurbulenceElement {
    pub(in crate::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeTurbulenceElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeTurbulenceElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeTurbulenceElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeTurbulenceElement {}

impl Handle for SvgfeTurbulenceElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeTurbulenceElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGFETurbulenceElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgfeTurbulenceElement {
    /// `SVGFETurbulenceElement.baseFrequencyX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "baseFrequencyX"))]
    pub fn base_frequency_x(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFETurbulenceElement.baseFrequencyY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "baseFrequencyY"))]
    pub fn base_frequency_y(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFETurbulenceElement.numOctaves`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "numOctaves"))]
    pub fn num_octaves(&self) -> SvgAnimatedInteger {
        match self.absent {}
    }

    /// `SVGFETurbulenceElement.seed`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "seed"))]
    pub fn seed(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFETurbulenceElement.stitchTiles`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "stitchTiles"))]
    pub fn stitch_tiles(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGFETurbulenceElement.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGFETurbulenceElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFETurbulenceElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFETurbulenceElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFETurbulenceElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }
}

impl SvgfeTurbulenceElement {
    /// `SVGFETurbulenceElement.result`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "result"))]
    pub fn result(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

impl SvgfeTurbulenceElement {
    /// `SVGFETurbulenceElement.SVG_TURBULENCE_TYPE_UNKNOWN`.
    pub const SVG_TURBULENCE_TYPE_UNKNOWN: u16 = 0;

    /// `SVGFETurbulenceElement.SVG_TURBULENCE_TYPE_FRACTALNOISE`.
    pub const SVG_TURBULENCE_TYPE_FRACTALNOISE: u16 = 1;

    /// `SVGFETurbulenceElement.SVG_TURBULENCE_TYPE_TURBULENCE`.
    pub const SVG_TURBULENCE_TYPE_TURBULENCE: u16 = 2;

    /// `SVGFETurbulenceElement.SVG_STITCHTYPE_UNKNOWN`.
    pub const SVG_STITCHTYPE_UNKNOWN: u16 = 0;

    /// `SVGFETurbulenceElement.SVG_STITCHTYPE_STITCH`.
    pub const SVG_STITCHTYPE_STITCH: u16 = 1;

    /// `SVGFETurbulenceElement.SVG_STITCHTYPE_NOSTITCH`.
    pub const SVG_STITCHTYPE_NOSTITCH: u16 = 2;
}
