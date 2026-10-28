// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlFieldSetElement {
    /// `HTMLFieldSetElement.disabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "disabled"))]
    pub fn disabled(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLFieldSetElement.disabled`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "disabled"))]
    pub fn set_disabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFieldSetElement.form`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "form"))]
    pub fn form(&self) -> Option<HtmlFormElement> {
        match self.absent {}
    }

    /// `HTMLFieldSetElement.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `HTMLFieldSetElement.name`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "name"))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFieldSetElement.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `HTMLFieldSetElement.elements`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "elements"))]
    pub fn elements(&self) -> HtmlCollection {
        match self.absent {}
    }

    /// `HTMLFieldSetElement.willValidate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "willValidate"))]
    pub fn will_validate(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLFieldSetElement.validity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "validity"))]
    pub fn validity(&self) -> ValidityState {
        match self.absent {}
    }

    /// `HTMLFieldSetElement.validationMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "validationMessage"))]
    pub fn validation_message(&self) -> String {
        match self.absent {}
    }
}

impl HtmlFieldSetElement {
    /// `HTMLFieldSetElement.checkValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "checkValidity"))]
    pub fn check_validity(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLFieldSetElement.reportValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reportValidity"))]
    pub fn report_validity(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLFieldSetElement.setCustomValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setCustomValidity"))]
    pub fn set_custom_validity(&self, error: &str) {
        let _ = error;
        match self.absent {}
    }
}

/// `HTMLLegendElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLLegendElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLLegendElement"))]
pub struct HtmlLegendElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlLegendElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlLegendElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlLegendElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlLegendElement {}

impl Handle for HtmlLegendElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlLegendElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLLegendElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlLegendElement {
    /// `HTMLLegendElement.form`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "form"))]
    pub fn form(&self) -> Option<HtmlFormElement> {
        match self.absent {}
    }

    /// `HTMLLegendElement.align`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLLegendElement.align`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "align"))]
    pub fn align(&self) -> String {
        match self.absent {}
    }

    /// `HTMLLegendElement.align`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLLegendElement.align`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "align"))]
    pub fn set_align(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
