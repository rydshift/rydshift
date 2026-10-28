// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGElement"))]
pub struct SvgElement {
    pub(in crate::web::sys) parent: Element,
}

impl std::ops::Deref for SvgElement {
    type Target = Element;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Element {
        &self.parent
    }
}

impl Clone for SvgElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgElement {}

impl Handle for SvgElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgElement {
    /// `SVGElement.className`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGElement.className`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "className"))]
    pub fn class_name(&self) -> SvgAnimatedString {
        match self.absent {}
    }

    /// `SVGElement.ownerSVGElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ownerSVGElement"))]
    pub fn owner_svg_element(&self) -> Option<SvgsvgElement> {
        match self.absent {}
    }

    /// `SVGElement.viewportElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "viewportElement"))]
    pub fn viewport_element(&self) -> Option<SvgElement> {
        match self.absent {}
    }
}

/// `SVGGraphicsElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGGraphicsElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGGraphicsElement"))]
pub struct SvgGraphicsElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgGraphicsElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgGraphicsElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgGraphicsElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgGraphicsElement {}

impl Handle for SvgGraphicsElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgGraphicsElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGGraphicsElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgGraphicsElement {
    /// `SVGGraphicsElement.transform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "transform"))]
    pub fn transform(&self) -> SvgAnimatedTransformList {
        match self.absent {}
    }

    /// `SVGGraphicsElement.requiredExtensions`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "requiredExtensions"))]
    pub fn required_extensions(&self) -> SvgStringList {
        match self.absent {}
    }

    /// `SVGGraphicsElement.systemLanguage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "systemLanguage"))]
    pub fn system_language(&self) -> SvgStringList {
        match self.absent {}
    }
}

/// `SVGGeometryElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGGeometryElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGGeometryElement"))]
pub struct SvgGeometryElement {
    pub(in crate::web::sys) parent: SvgGraphicsElement,
}

impl std::ops::Deref for SvgGeometryElement {
    type Target = SvgGraphicsElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgGraphicsElement {
        &self.parent
    }
}

impl Clone for SvgGeometryElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgGeometryElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgGeometryElement {}

impl Handle for SvgGeometryElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgGeometryElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGGeometryElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
