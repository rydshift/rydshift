// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLHRElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLHRElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLHRElement"))]
pub struct HtmlhrElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlhrElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlhrElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlhrElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlhrElement {}

impl Handle for HtmlhrElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlhrElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLHRElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlhrElement {
    /// `HTMLHRElement.align`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLHRElement.align`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "align"))]
    pub fn align(&self) -> String {
        match self.absent {}
    }

    /// `HTMLHRElement.align`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLHRElement.align`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "align"))]
    pub fn set_align(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLHRElement.color`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLHRElement.color`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "color"))]
    pub fn color(&self, feature: crate::web::sys::features::HtmlhrElementColor) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLHRElement.color`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLHRElement.color`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "color"))]
    pub fn set_color(&self, feature: crate::web::sys::features::HtmlhrElementColor, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLHRElement.noShade`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLHRElement.noShade`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "noShade"))]
    pub fn no_shade(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLHRElement.noShade`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLHRElement.noShade`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "noShade"))]
    pub fn set_no_shade(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLHRElement.size`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLHRElement.size`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> String {
        match self.absent {}
    }

    /// `HTMLHRElement.size`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLHRElement.size`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "size"))]
    pub fn set_size(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLHRElement.width`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLHRElement.width`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> String {
        match self.absent {}
    }

    /// `HTMLHRElement.width`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLHRElement.width`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "width"))]
    pub fn set_width(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLPreElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLPreElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLPreElement"))]
pub struct HtmlPreElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlPreElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlPreElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlPreElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlPreElement {}

impl Handle for HtmlPreElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlPreElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLPreElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
