// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLOutputElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLOutputElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLOutputElement"))]
pub struct HtmlOutputElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlOutputElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlOutputElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlOutputElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlOutputElement {}

impl Handle for HtmlOutputElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlOutputElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLOutputElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlOutputElement {
    /// `HTMLOutputElement.htmlFor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "htmlFor"))]
    pub fn html_for(&self) -> DomTokenList {
        match self.absent {}
    }

    /// `HTMLOutputElement.form`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "form"))]
    pub fn form(&self) -> Option<HtmlFormElement> {
        match self.absent {}
    }

    /// `HTMLOutputElement.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `HTMLOutputElement.name`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "name"))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLOutputElement.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `HTMLOutputElement.defaultValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "defaultValue"))]
    pub fn default_value(&self) -> String {
        match self.absent {}
    }

    /// `HTMLOutputElement.defaultValue`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "defaultValue"))]
    pub fn set_default_value(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLOutputElement.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "value"))]
    pub fn value(&self) -> String {
        match self.absent {}
    }

    /// `HTMLOutputElement.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "value"))]
    pub fn set_value(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLOutputElement.willValidate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "willValidate"))]
    pub fn will_validate(&self) -> bool {
        match self.absent {}
    }
}

impl HtmlOutputElement {
    /// `HTMLOutputElement.validity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "validity"))]
    pub fn validity(&self) -> ValidityState {
        match self.absent {}
    }

    /// `HTMLOutputElement.validationMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "validationMessage"))]
    pub fn validation_message(&self) -> String {
        match self.absent {}
    }

    /// `HTMLOutputElement.checkValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "checkValidity"))]
    pub fn check_validity(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLOutputElement.reportValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "reportValidity"))]
    pub fn report_validity(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLOutputElement.setCustomValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setCustomValidity"))]
    pub fn set_custom_validity(&self, error: &str) {
        let _ = error;
        match self.absent {}
    }

    /// `HTMLOutputElement.labels`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "labels"))]
    pub fn labels(&self) -> NodeList {
        match self.absent {}
    }
}

/// `HTMLProgressElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLProgressElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLProgressElement"))]
pub struct HtmlProgressElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlProgressElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlProgressElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlProgressElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlProgressElement {}

impl Handle for HtmlProgressElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlProgressElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLProgressElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
