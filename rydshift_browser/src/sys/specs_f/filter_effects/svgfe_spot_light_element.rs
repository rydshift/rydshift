// What `filter-effects` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGFESpotLightElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFESpotLightElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGFESpotLightElement"))]
pub struct SvgfeSpotLightElement {
    pub(in crate::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeSpotLightElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeSpotLightElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeSpotLightElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeSpotLightElement {}

impl Handle for SvgfeSpotLightElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeSpotLightElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGFESpotLightElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgfeSpotLightElement {
    /// `SVGFESpotLightElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFESpotLightElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFESpotLightElement.z`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "z"))]
    pub fn z(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFESpotLightElement.pointsAtX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "pointsAtX"))]
    pub fn points_at_x(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFESpotLightElement.pointsAtY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "pointsAtY"))]
    pub fn points_at_y(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFESpotLightElement.pointsAtZ`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "pointsAtZ"))]
    pub fn points_at_z(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFESpotLightElement.specularExponent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "specularExponent"))]
    pub fn specular_exponent(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }

    /// `SVGFESpotLightElement.limitingConeAngle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "limitingConeAngle"))]
    pub fn limiting_cone_angle(&self) -> SvgAnimatedNumber {
        match self.absent {}
    }
}

/// `SVGFEDisplacementMapElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFEDisplacementMapElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGFEDisplacementMapElement"))]
pub struct SvgfeDisplacementMapElement {
    pub(in crate::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeDisplacementMapElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeDisplacementMapElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeDisplacementMapElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeDisplacementMapElement {}

impl Handle for SvgfeDisplacementMapElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeDisplacementMapElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGFEDisplacementMapElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
