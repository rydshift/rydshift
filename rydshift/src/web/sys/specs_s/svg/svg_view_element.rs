// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGViewElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGViewElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGViewElement"))]
pub struct SvgViewElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgViewElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgViewElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgViewElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgViewElement {}

impl Handle for SvgViewElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgViewElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGViewElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgViewElement {
    /// `SVGViewElement.viewBox`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "viewBox"))]
    pub fn view_box(&self) -> SvgAnimatedRect {
        match self.absent {}
    }

    /// `SVGViewElement.preserveAspectRatio`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "preserveAspectRatio"))]
    pub fn preserve_aspect_ratio(&self) -> SvgAnimatedPreserveAspectRatio {
        match self.absent {}
    }
}

impl Document {
    /// `Document.rootElement`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.rootElement`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rootElement"))]
    pub fn root_element(
        &self,
        feature: crate::web::sys::features::DocumentRootElement,
    ) -> Option<SvgsvgElement> {
        let _ = feature;
        match self.absent {}
    }
}

impl SvgfeImageElement {
    /// `SVGFEImageElement.href`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "href"))]
    pub fn href(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}

impl SvgAnimationElement {
    /// `SVGAnimationElement.requiredExtensions`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "requiredExtensions"))]
    pub fn required_extensions(&self) -> SvgStringList {
        match self.absent {}
    }

    /// `SVGAnimationElement.systemLanguage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "systemLanguage"))]
    pub fn system_language(&self) -> SvgStringList {
        match self.absent {}
    }
}

impl SvgmPathElement {
    /// `SVGMPathElement.href`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "href"))]
    pub fn href(&self) -> SvgAnimatedString {
        match self.absent {}
    }
}
