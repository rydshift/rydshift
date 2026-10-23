// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlButtonElement {
    /// `HTMLButtonElement.type`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "type"))]
    pub fn set_type_(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLButtonElement.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "value"))]
    pub fn value(&self) -> String {
        match self.absent {}
    }

    /// `HTMLButtonElement.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "value"))]
    pub fn set_value(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLButtonElement.willValidate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "willValidate"))]
    pub fn will_validate(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLButtonElement.validity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "validity"))]
    pub fn validity(&self) -> ValidityState {
        match self.absent {}
    }

    /// `HTMLButtonElement.validationMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "validationMessage"))]
    pub fn validation_message(&self) -> String {
        match self.absent {}
    }

    /// `HTMLButtonElement.checkValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "checkValidity"))]
    pub fn check_validity(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLButtonElement.reportValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "reportValidity"))]
    pub fn report_validity(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLButtonElement.setCustomValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setCustomValidity"))]
    pub fn set_custom_validity(&self, error: &str) {
        let _ = error;
        match self.absent {}
    }

    /// `HTMLButtonElement.labels`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "labels"))]
    pub fn labels(&self) -> NodeList {
        match self.absent {}
    }
}

impl HtmlButtonElement {
    /// `HTMLButtonElement.popoverTargetElement`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLButtonElement.popoverTargetElement`).
    #[cfg_attr(rydshift, rydshift::host(getter = "popoverTargetElement"))]
    pub fn popover_target_element(
        &self,
        feature: crate::features::HtmlButtonElementPopoverTargetElement,
    ) -> Option<Element> {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLButtonElement.popoverTargetElement`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLButtonElement.popoverTargetElement`).
    #[cfg_attr(rydshift, rydshift::host(setter = "popoverTargetElement"))]
    pub fn set_popover_target_element(
        &self,
        feature: crate::features::HtmlButtonElementPopoverTargetElement,
        value: Option<&Element>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLButtonElement.popoverTargetAction`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLButtonElement.popoverTargetAction`).
    #[cfg_attr(rydshift, rydshift::host(getter = "popoverTargetAction"))]
    pub fn popover_target_action(
        &self,
        feature: crate::features::HtmlButtonElementPopoverTargetAction,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLButtonElement.popoverTargetAction`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLButtonElement.popoverTargetAction`).
    #[cfg_attr(rydshift, rydshift::host(setter = "popoverTargetAction"))]
    pub fn set_popover_target_action(
        &self,
        feature: crate::features::HtmlButtonElementPopoverTargetAction,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `HTMLSelectElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLSelectElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLSelectElement"))]
pub struct HtmlSelectElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlSelectElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlSelectElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlSelectElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlSelectElement {}

impl Handle for HtmlSelectElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlSelectElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLSelectElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
