// What `filter-effects` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGFilterElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFilterElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGFilterElement"))]
pub struct SvgFilterElement {
    pub(in crate::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgFilterElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgFilterElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgFilterElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgFilterElement {}

impl Handle for SvgFilterElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgFilterElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGFilterElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgFilterElement {
    /// `SVGFilterElement.filterUnits`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "filterUnits"))]
    pub fn filter_units(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGFilterElement.primitiveUnits`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "primitiveUnits"))]
    pub fn primitive_units(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGFilterElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFilterElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFilterElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFilterElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }
}

/// `SVGFEBlendElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFEBlendElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "SVGFEBlendElement"))]
pub struct SvgfeBlendElement {
    pub(in crate::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeBlendElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeBlendElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeBlendElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeBlendElement {}

impl Handle for SvgfeBlendElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeBlendElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGFEBlendElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgfeBlendElement {
    /// `SVGFEBlendElement.in1`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "in1"))]
    pub fn in_1(&self) -> SvgAnimatedString {
        match self.absent {}
    }

    /// `SVGFEBlendElement.in2`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "in2"))]
    pub fn in_2(&self) -> SvgAnimatedString {
        match self.absent {}
    }

    /// `SVGFEBlendElement.mode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "mode"))]
    pub fn mode(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGFEBlendElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEBlendElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEBlendElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEBlendElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEBlendElement.result`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "result"))]
    pub fn result(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}
