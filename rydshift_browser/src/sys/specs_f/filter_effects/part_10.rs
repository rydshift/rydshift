// What `filter-effects` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgfeGaussianBlurElement {
    /// `SVGFEGaussianBlurElement.in1`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "in1"))]
    pub fn in_1(&self) -> SvgAnimatedString {
        match self.absent {}
    }

    /// `SVGFEGaussianBlurElement.stdDeviationX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "stdDeviationX"))]
    pub fn std_deviation_x(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFEGaussianBlurElement.stdDeviationY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "stdDeviationY"))]
    pub fn std_deviation_y(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFEGaussianBlurElement.edgeMode`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.SVGFEGaussianBlurElement.edgeMode`).
    #[cfg_attr(rydshift, rydshift::host(getter = "edgeMode"))]
    pub fn edge_mode(
        &self,
        feature: crate::features::SvgfeGaussianBlurElementEdgeMode,
    ) -> SvgAnimatedEnumeration {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGFEGaussianBlurElement.setStdDeviation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setStdDeviation"))]
    pub fn set_std_deviation(&self, std_deviation_x: f32, std_deviation_y: f32) {
        let _ = (std_deviation_x, std_deviation_y);
        match self.absent {}
    }

    /// `SVGFEGaussianBlurElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEGaussianBlurElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEGaussianBlurElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEGaussianBlurElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEGaussianBlurElement.result`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "result"))]
    pub fn result(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

impl SvgfeGaussianBlurElement {
    /// `SVGFEGaussianBlurElement.SVG_EDGEMODE_UNKNOWN`.
    pub const SVG_EDGEMODE_UNKNOWN: u16 = 0;

    /// `SVGFEGaussianBlurElement.SVG_EDGEMODE_DUPLICATE`.
    pub const SVG_EDGEMODE_DUPLICATE: u16 = 1;

    /// `SVGFEGaussianBlurElement.SVG_EDGEMODE_WRAP`.
    pub const SVG_EDGEMODE_WRAP: u16 = 2;

    /// `SVGFEGaussianBlurElement.SVG_EDGEMODE_NONE`.
    pub const SVG_EDGEMODE_NONE: u16 = 3;
}

/// `SVGFEImageElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFEImageElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGFEImageElement"))]
pub struct SvgfeImageElement {
    pub(in crate::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeImageElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeImageElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeImageElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeImageElement {}

impl Handle for SvgfeImageElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeImageElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGFEImageElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgfeImageElement {
    /// `SVGFEImageElement.preserveAspectRatio`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "preserveAspectRatio"))]
    pub fn preserve_aspect_ratio(&self) -> SvgAnimatedPreserveAspectRatio {
        match self.absent {}
    }

    /// `SVGFEImageElement.crossOrigin`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGFEImageElement.crossOrigin`).
    #[cfg_attr(rydshift, rydshift::host(getter = "crossOrigin"))]
    pub fn cross_origin(
        &self,
        feature: crate::features::SvgfeImageElementCrossOrigin,
    ) -> SvgAnimatedString {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGFEImageElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEImageElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEImageElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEImageElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEImageElement.result`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "result"))]
    pub fn result(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}
