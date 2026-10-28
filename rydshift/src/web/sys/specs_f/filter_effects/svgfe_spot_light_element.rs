// What `filter-effects` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGFESpotLightElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFESpotLightElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGFESpotLightElement"))]
pub struct SvgfeSpotLightElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeSpotLightElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeSpotLightElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeSpotLightElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeSpotLightElement {}

impl Handle for SvgfeSpotLightElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeSpotLightElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGFESpotLightElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgfeSpotLightElement {
    /// `SVGFESpotLightElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFESpotLightElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFESpotLightElement.z`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "z"))]
    pub fn z(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFESpotLightElement.pointsAtX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pointsAtX"))]
    pub fn points_at_x(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFESpotLightElement.pointsAtY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pointsAtY"))]
    pub fn points_at_y(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFESpotLightElement.pointsAtZ`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pointsAtZ"))]
    pub fn points_at_z(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFESpotLightElement.specularExponent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "specularExponent"))]
    pub fn specular_exponent(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFESpotLightElement.limitingConeAngle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "limitingConeAngle"))]
    pub fn limiting_cone_angle(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }
}

/// `SVGFEDisplacementMapElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFEDisplacementMapElement).
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "SVGFEDisplacementMapElement")
)]
pub struct SvgfeDisplacementMapElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeDisplacementMapElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeDisplacementMapElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeDisplacementMapElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeDisplacementMapElement {}

impl Handle for SvgfeDisplacementMapElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeDisplacementMapElement {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "SVGFEDisplacementMapElement")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
