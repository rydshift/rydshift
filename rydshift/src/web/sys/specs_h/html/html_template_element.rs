// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLTemplateElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLTemplateElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLTemplateElement"))]
pub struct HtmlTemplateElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlTemplateElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlTemplateElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlTemplateElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlTemplateElement {}

impl Handle for HtmlTemplateElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlTemplateElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLTemplateElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlTemplateElement {
    /// `HTMLTemplateElement.content`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "content"))]
    pub fn content(&self) -> DocumentFragment {
        match self.absent {}
    }

    /// `HTMLTemplateElement.htmlFor`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLTemplateElement.htmlFor`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "htmlFor"))]
    pub fn html_for(
        &self,
        feature: crate::web::sys::features::HtmlTemplateElementHtmlFor,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLTemplateElement.htmlFor`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLTemplateElement.htmlFor`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "htmlFor"))]
    pub fn set_html_for(
        &self,
        feature: crate::web::sys::features::HtmlTemplateElementHtmlFor,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLTemplateElement.shadowRootMode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "shadowRootMode"))]
    pub fn shadow_root_mode(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTemplateElement.shadowRootMode`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "shadowRootMode"))]
    pub fn set_shadow_root_mode(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTemplateElement.shadowRootDelegatesFocus`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootDelegatesFocus`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "shadowRootDelegatesFocus"))]
    pub fn shadow_root_delegates_focus(
        &self,
        feature: crate::web::sys::features::HtmlTemplateElementShadowRootDelegatesFocus,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLTemplateElement.shadowRootDelegatesFocus`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootDelegatesFocus`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "shadowRootDelegatesFocus"))]
    pub fn set_shadow_root_delegates_focus(
        &self,
        feature: crate::web::sys::features::HtmlTemplateElementShadowRootDelegatesFocus,
        value: bool,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLTemplateElement.shadowRootSerializable`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootSerializable`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "shadowRootSerializable"))]
    pub fn shadow_root_serializable(
        &self,
        feature: crate::web::sys::features::HtmlTemplateElementShadowRootSerializable,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLTemplateElement.shadowRootSerializable`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootSerializable`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "shadowRootSerializable"))]
    pub fn set_shadow_root_serializable(
        &self,
        feature: crate::web::sys::features::HtmlTemplateElementShadowRootSerializable,
        value: bool,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLTemplateElement.shadowRootSlotAssignment`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLTemplateElement.shadowRootSlotAssignment`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "shadowRootSlotAssignment"))]
    pub fn shadow_root_slot_assignment(
        &self,
        feature: crate::web::sys::features::HtmlTemplateElementShadowRootSlotAssignment,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }
}
