// What `filter-effects` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGFESpecularLightingElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFESpecularLightingElement).
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "SVGFESpecularLightingElement")
)]
pub struct SvgfeSpecularLightingElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeSpecularLightingElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeSpecularLightingElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeSpecularLightingElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeSpecularLightingElement {}

impl Handle for SvgfeSpecularLightingElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeSpecularLightingElement {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "SVGFESpecularLightingElement")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgfeSpecularLightingElement {
    /// `SVGFESpecularLightingElement.in1`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "in1"))]
    pub fn in_1(&self) -> SvgAnimatedString {
        match self.absent {}
    }

    /// `SVGFESpecularLightingElement.surfaceScale`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "surfaceScale"))]
    pub fn surface_scale(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFESpecularLightingElement.specularConstant`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "specularConstant"))]
    pub fn specular_constant(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFESpecularLightingElement.specularExponent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "specularExponent"))]
    pub fn specular_exponent(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFESpecularLightingElement.kernelUnitLengthX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "kernelUnitLengthX"))]
    pub fn kernel_unit_length_x(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFESpecularLightingElement.kernelUnitLengthY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "kernelUnitLengthY"))]
    pub fn kernel_unit_length_y(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFESpecularLightingElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFESpecularLightingElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFESpecularLightingElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFESpecularLightingElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }
}

impl SvgfeSpecularLightingElement {
    /// `SVGFESpecularLightingElement.result`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "result"))]
    pub fn result(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

/// `SVGFETileElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFETileElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGFETileElement"))]
pub struct SvgfeTileElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeTileElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeTileElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeTileElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeTileElement {}

impl Handle for SvgfeTileElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeTileElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGFETileElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
