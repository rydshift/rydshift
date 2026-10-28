// What `SVG` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SVGStyleElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGStyleElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGStyleElement"))]
pub struct SvgStyleElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgStyleElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgStyleElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgStyleElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgStyleElement {}

impl Handle for SvgStyleElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgStyleElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGStyleElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgStyleElement {
    /// `SVGStyleElement.type`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGStyleElement.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `SVGStyleElement.type`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGStyleElement.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "type"))]
    pub fn set_type_(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGStyleElement.media`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "media"))]
    pub fn media(&self) -> String {
        match self.absent {}
    }

    /// `SVGStyleElement.media`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "media"))]
    pub fn set_media(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGStyleElement.title`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// `SVGStyleElement.title`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "title"))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGStyleElement.disabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "disabled"))]
    pub fn disabled(&self) -> bool {
        match self.absent {}
    }

    /// `SVGStyleElement.disabled`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "disabled"))]
    pub fn set_disabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `SVGTransform`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGTransform).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGTransform"))]
pub struct SvgTransform {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SvgTransform {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgTransform {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgTransform {}

impl Handle for SvgTransform {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgTransform {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGTransform"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
