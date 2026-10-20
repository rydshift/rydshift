// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLFieldSetElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLFieldSetElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLFieldSetElement"))]
pub struct HtmlFieldSetElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlFieldSetElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlFieldSetElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlFieldSetElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlFieldSetElement {}

impl Handle for HtmlFieldSetElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlFieldSetElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLFieldSetElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlFieldSetElement {
    /// `HTMLFieldSetElement.disabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "disabled"))]
    pub fn disabled(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLFieldSetElement.disabled`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "disabled"))]
    pub fn set_disabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFieldSetElement.form`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "form"))]
    pub fn form(&self) -> Option<HtmlFormElement> {
        match self.absent {}
    }

    /// `HTMLFieldSetElement.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `HTMLFieldSetElement.name`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "name"))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFieldSetElement.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `HTMLFieldSetElement.elements`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "elements"))]
    pub fn elements(&self) -> HtmlCollection {
        match self.absent {}
    }

    /// `HTMLFieldSetElement.willValidate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "willValidate"))]
    pub fn will_validate(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLFieldSetElement.validity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "validity"))]
    pub fn validity(&self) -> ValidityState {
        match self.absent {}
    }

    /// `HTMLFieldSetElement.validationMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "validationMessage"))]
    pub fn validation_message(&self) -> String {
        match self.absent {}
    }
}

impl HtmlFieldSetElement {
    /// `HTMLFieldSetElement.checkValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "checkValidity"))]
    pub fn check_validity(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLFieldSetElement.reportValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "reportValidity"))]
    pub fn report_validity(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLFieldSetElement.setCustomValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setCustomValidity"))]
    pub fn set_custom_validity(&self, error: &str) {
        let _ = error;
        match self.absent {}
    }
}

/// `HTMLLegendElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLLegendElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLLegendElement"))]
pub struct HtmlLegendElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlLegendElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlLegendElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlLegendElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlLegendElement {}

impl Handle for HtmlLegendElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlLegendElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLLegendElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
