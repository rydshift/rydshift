// What `css-masking` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGClipPathElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGClipPathElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGClipPathElement"))]
pub struct SvgClipPathElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgClipPathElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgClipPathElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgClipPathElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgClipPathElement {}

impl Handle for SvgClipPathElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgClipPathElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGClipPathElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgClipPathElement {
    /// `SVGClipPathElement.clipPathUnits`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "clipPathUnits"))]
    pub fn clip_path_units(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGClipPathElement.transform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "transform"))]
    pub fn transform(&self) -> SvgAnimatedTransformList {
        match self.absent {}
    }
}

/// `SVGMaskElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGMaskElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGMaskElement"))]
pub struct SvgMaskElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgMaskElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgMaskElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgMaskElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgMaskElement {}

impl Handle for SvgMaskElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgMaskElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGMaskElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgMaskElement {
    /// `SVGMaskElement.maskUnits`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maskUnits"))]
    pub fn mask_units(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGMaskElement.maskContentUnits`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maskContentUnits"))]
    pub fn mask_content_units(&self) -> SvgAnimatedEnumeration {
        match self.absent {}
    }

    /// `SVGMaskElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGMaskElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGMaskElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGMaskElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }
}
