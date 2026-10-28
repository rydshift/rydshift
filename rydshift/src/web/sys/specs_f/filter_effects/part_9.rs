// What `filter-effects` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgfeDropShadowElement {
    /// `SVGFEDropShadowElement.result`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "result"))]
    pub fn result(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

/// `SVGFEFloodElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFEFloodElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGFEFloodElement"))]
pub struct SvgfeFloodElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeFloodElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeFloodElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeFloodElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeFloodElement {}

impl Handle for SvgfeFloodElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeFloodElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGFEFloodElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgfeFloodElement {
    /// `SVGFEFloodElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEFloodElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEFloodElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEFloodElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> SvgAnimatedLength {
        match self.absent {}
    }

    /// `SVGFEFloodElement.result`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "result"))]
    pub fn result(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

/// `SVGFEGaussianBlurElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGFEGaussianBlurElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGFEGaussianBlurElement"))]
pub struct SvgfeGaussianBlurElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgfeGaussianBlurElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgfeGaussianBlurElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgfeGaussianBlurElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgfeGaussianBlurElement {}

impl Handle for SvgfeGaussianBlurElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgfeGaussianBlurElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGFEGaussianBlurElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
