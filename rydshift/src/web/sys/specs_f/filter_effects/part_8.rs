// What `filter-effects` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgfeDisplacementMapElement {
    /// `SVGFEDisplacementMapElement.in1`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "in1"))]
    pub fn in_1(&self) -> SvgAnimatedString {
        match self.absent {}
    }

    /// `SVGFEDisplacementMapElement.in2`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "in2"))]
    pub fn in_2(&self) -> SvgAnimatedString {
        match self.absent {}
    }

    /// `SVGFEDisplacementMapElement.scale`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scale"))]
    pub fn scale(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFEDisplacementMapElement.xChannelSelector`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "xChannelSelector"))]
    pub fn x_channel_selector(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGFEDisplacementMapElement.yChannelSelector`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "yChannelSelector"))]
    pub fn y_channel_selector(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGFEDisplacementMapElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEDisplacementMapElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEDisplacementMapElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEDisplacementMapElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEDisplacementMapElement.result`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "result"))]
    pub fn result(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

impl SvgfeDisplacementMapElement {
    /// `SVGFEDisplacementMapElement.SVG_CHANNEL_UNKNOWN`.
    pub const SVG_CHANNEL_UNKNOWN: u16 = 0;

    /// `SVGFEDisplacementMapElement.SVG_CHANNEL_R`.
    pub const SVG_CHANNEL_R: u16 = 1;

    /// `SVGFEDisplacementMapElement.SVG_CHANNEL_G`.
    pub const SVG_CHANNEL_G: u16 = 2;

    /// `SVGFEDisplacementMapElement.SVG_CHANNEL_B`.
    pub const SVG_CHANNEL_B: u16 = 3;

    /// `SVGFEDisplacementMapElement.SVG_CHANNEL_A`.
    pub const SVG_CHANNEL_A: u16 = 4;
}

/// `SVGFEDropShadowElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFEDropShadowElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGFEDropShadowElement"))]
pub struct SvgfeDropShadowElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeDropShadowElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeDropShadowElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeDropShadowElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeDropShadowElement {}

impl Handle for SvgfeDropShadowElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeDropShadowElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGFEDropShadowElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgfeDropShadowElement {
    /// `SVGFEDropShadowElement.in1`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "in1"))]
    pub fn in_1(&self) -> SvgAnimatedString {
        match self.absent {}
    }

    /// `SVGFEDropShadowElement.dx`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "dx"))]
    pub fn dx(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFEDropShadowElement.dy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "dy"))]
    pub fn dy(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFEDropShadowElement.stdDeviationX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "stdDeviationX"))]
    pub fn std_deviation_x(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFEDropShadowElement.stdDeviationY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "stdDeviationY"))]
    pub fn std_deviation_y(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFEDropShadowElement.setStdDeviation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setStdDeviation"))]
    pub fn set_std_deviation(&self, std_deviation_x: f32, std_deviation_y: f32) {
        let _ = (std_deviation_x, std_deviation_y);
        match self.absent {}
    }

    /// `SVGFEDropShadowElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEDropShadowElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEDropShadowElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEDropShadowElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }
}
