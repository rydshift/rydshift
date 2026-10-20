// What `filter-effects` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGFEComponentTransferElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFEComponentTransferElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGFEComponentTransferElement"))]
pub struct SvgfeComponentTransferElement {
    pub(in crate::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeComponentTransferElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeComponentTransferElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeComponentTransferElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeComponentTransferElement {}

impl Handle for SvgfeComponentTransferElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeComponentTransferElement {
    #[cfg_attr(
        rydshift,
        rydshift::host(instance_of = "SVGFEComponentTransferElement")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgfeComponentTransferElement {
    /// `SVGFEComponentTransferElement.in1`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "in1"))]
    pub fn in_1(&self) -> SvgAnimatedString {
        match self.absent {}
    }

    /// `SVGFEComponentTransferElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEComponentTransferElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEComponentTransferElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEComponentTransferElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEComponentTransferElement.result`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "result"))]
    pub fn result(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

/// `SVGComponentTransferFunctionElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGComponentTransferFunctionElement).
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift::host(interface = "SVGComponentTransferFunctionElement")
)]
pub struct SvgComponentTransferFunctionElement {
    pub(in crate::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgComponentTransferFunctionElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgComponentTransferFunctionElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgComponentTransferFunctionElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgComponentTransferFunctionElement {}

impl Handle for SvgComponentTransferFunctionElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgComponentTransferFunctionElement {
    #[cfg_attr(
        rydshift,
        rydshift::host(instance_of = "SVGComponentTransferFunctionElement")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgComponentTransferFunctionElement {
    /// `SVGComponentTransferFunctionElement.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGComponentTransferFunctionElement.tableValues`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "tableValues"))]
    pub fn table_values(&self) -> SvgAnimatedNumberList {
        match self.absent {}
    }

    /// `SVGComponentTransferFunctionElement.slope`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "slope"))]
    pub fn slope(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGComponentTransferFunctionElement.intercept`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "intercept"))]
    pub fn intercept(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGComponentTransferFunctionElement.amplitude`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "amplitude"))]
    pub fn amplitude(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGComponentTransferFunctionElement.exponent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "exponent"))]
    pub fn exponent(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGComponentTransferFunctionElement.offset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "offset"))]
    pub fn offset(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }
}

impl SvgComponentTransferFunctionElement {
    /// `SVGComponentTransferFunctionElement.SVG_FECOMPONENTTRANSFER_TYPE_UNKNOWN`.
    pub const SVG_FECOMPONENTTRANSFER_TYPE_UNKNOWN: u16 = 0;

    /// `SVGComponentTransferFunctionElement.SVG_FECOMPONENTTRANSFER_TYPE_IDENTITY`.
    pub const SVG_FECOMPONENTTRANSFER_TYPE_IDENTITY: u16 = 1;

    /// `SVGComponentTransferFunctionElement.SVG_FECOMPONENTTRANSFER_TYPE_TABLE`.
    pub const SVG_FECOMPONENTTRANSFER_TYPE_TABLE: u16 = 2;

    /// `SVGComponentTransferFunctionElement.SVG_FECOMPONENTTRANSFER_TYPE_DISCRETE`.
    pub const SVG_FECOMPONENTTRANSFER_TYPE_DISCRETE: u16 = 3;

    /// `SVGComponentTransferFunctionElement.SVG_FECOMPONENTTRANSFER_TYPE_LINEAR`.
    pub const SVG_FECOMPONENTTRANSFER_TYPE_LINEAR: u16 = 4;

    /// `SVGComponentTransferFunctionElement.SVG_FECOMPONENTTRANSFER_TYPE_GAMMA`.
    pub const SVG_FECOMPONENTTRANSFER_TYPE_GAMMA: u16 = 5;
}
