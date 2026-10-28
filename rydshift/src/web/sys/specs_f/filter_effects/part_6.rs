// What `filter-effects` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgfeDiffuseLightingElement {
    /// `SVGFEDiffuseLightingElement.in1`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "in1"))]
    pub fn in_1(&self) -> SvgAnimatedString {
        match self.absent {}
    }

    /// `SVGFEDiffuseLightingElement.surfaceScale`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "surfaceScale"))]
    pub fn surface_scale(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFEDiffuseLightingElement.diffuseConstant`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "diffuseConstant"))]
    pub fn diffuse_constant(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFEDiffuseLightingElement.kernelUnitLengthX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "kernelUnitLengthX"))]
    pub fn kernel_unit_length_x(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFEDiffuseLightingElement.kernelUnitLengthY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "kernelUnitLengthY"))]
    pub fn kernel_unit_length_y(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFEDiffuseLightingElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEDiffuseLightingElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEDiffuseLightingElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEDiffuseLightingElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEDiffuseLightingElement.result`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "result"))]
    pub fn result(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

/// `SVGFEDistantLightElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFEDistantLightElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGFEDistantLightElement"))]
pub struct SvgfeDistantLightElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeDistantLightElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeDistantLightElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeDistantLightElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeDistantLightElement {}

impl Handle for SvgfeDistantLightElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeDistantLightElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGFEDistantLightElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgfeDistantLightElement {
    /// `SVGFEDistantLightElement.azimuth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "azimuth"))]
    pub fn azimuth(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFEDistantLightElement.elevation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "elevation"))]
    pub fn elevation(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }
}

/// `SVGFEPointLightElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFEPointLightElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGFEPointLightElement"))]
pub struct SvgfePointLightElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfePointLightElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfePointLightElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfePointLightElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfePointLightElement {}

impl Handle for SvgfePointLightElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfePointLightElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGFEPointLightElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgfePointLightElement {
    /// `SVGFEPointLightElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFEPointLightElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFEPointLightElement.z`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "z"))]
    pub fn z(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }
}
