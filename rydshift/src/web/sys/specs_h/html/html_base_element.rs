// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLBaseElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLBaseElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLBaseElement"))]
pub struct HtmlBaseElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlBaseElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlBaseElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlBaseElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlBaseElement {}

impl Handle for HtmlBaseElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlBaseElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLBaseElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlBaseElement {
    /// `HTMLBaseElement.href`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "href"))]
    pub fn href(&self) -> String {
        match self.absent {}
    }

    /// `HTMLBaseElement.href`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "href"))]
    pub fn set_href(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLBaseElement.target`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "target"))]
    pub fn target(&self) -> String {
        match self.absent {}
    }

    /// `HTMLBaseElement.target`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "target"))]
    pub fn set_target(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLLinkElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLLinkElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLLinkElement"))]
pub struct HtmlLinkElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlLinkElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlLinkElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlLinkElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlLinkElement {}

impl Handle for HtmlLinkElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlLinkElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLLinkElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlLinkElement {
    /// `HTMLLinkElement.href`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "href"))]
    pub fn href(&self) -> String {
        match self.absent {}
    }

    /// `HTMLLinkElement.href`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "href"))]
    pub fn set_href(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLLinkElement.crossOrigin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "crossOrigin"))]
    pub fn cross_origin(&self) -> Option<String> {
        match self.absent {}
    }

    /// `HTMLLinkElement.crossOrigin`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "crossOrigin"))]
    pub fn set_cross_origin(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLLinkElement.rel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rel"))]
    pub fn rel(&self) -> String {
        match self.absent {}
    }

    /// `HTMLLinkElement.rel`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "rel"))]
    pub fn set_rel(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLLinkElement.as`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "as"))]
    pub fn as_(&self) -> String {
        match self.absent {}
    }

    /// `HTMLLinkElement.as`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "as"))]
    pub fn set_as_(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLLinkElement.relList`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "relList"))]
    pub fn rel_list(&self) -> DomTokenList {
        match self.absent {}
    }

    /// `HTMLLinkElement.media`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "media"))]
    pub fn media(&self) -> String {
        match self.absent {}
    }
}
