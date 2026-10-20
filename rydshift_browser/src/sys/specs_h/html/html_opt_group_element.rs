// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLOptGroupElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLOptGroupElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLOptGroupElement"))]
pub struct HtmlOptGroupElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlOptGroupElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlOptGroupElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlOptGroupElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlOptGroupElement {}

impl Handle for HtmlOptGroupElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlOptGroupElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLOptGroupElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlOptGroupElement {
    /// `HTMLOptGroupElement.disabled`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLOptGroupElement.disabled`).
    #[cfg_attr(rydshift, rydshift::host(getter = "disabled"))]
    pub fn disabled(&self, feature: crate::features::HtmlOptGroupElementDisabled) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLOptGroupElement.disabled`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLOptGroupElement.disabled`).
    #[cfg_attr(rydshift, rydshift::host(setter = "disabled"))]
    pub fn set_disabled(&self, feature: crate::features::HtmlOptGroupElementDisabled, value: bool) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLOptGroupElement.label`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `HTMLOptGroupElement.label`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLOptionElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLOptionElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLOptionElement"))]
pub struct HtmlOptionElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlOptionElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlOptionElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlOptionElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlOptionElement {}

impl Handle for HtmlOptionElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlOptionElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLOptionElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlOptionElement {
    /// `HTMLOptionElement.disabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "disabled"))]
    pub fn disabled(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLOptionElement.disabled`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "disabled"))]
    pub fn set_disabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLOptionElement.form`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "form"))]
    pub fn form(&self) -> Option<HtmlFormElement> {
        match self.absent {}
    }

    /// `HTMLOptionElement.label`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `HTMLOptionElement.label`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLOptionElement.defaultSelected`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "defaultSelected"))]
    pub fn default_selected(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLOptionElement.defaultSelected`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "defaultSelected"))]
    pub fn set_default_selected(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLOptionElement.selected`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "selected"))]
    pub fn selected(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLOptionElement.selected`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "selected", throws))]
    pub fn set_selected(&self, value: bool) -> Result<(), HtmlOptionElementSetSelectedError> {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLOptionElement.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "value"))]
    pub fn value(&self) -> String {
        match self.absent {}
    }
}
