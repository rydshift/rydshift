// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ElementInternals {
    /// `ElementInternals.shadowRoot`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "shadowRoot"))]
    pub fn shadow_root(&self) -> Option<ShadowRoot> {
        match self.absent {}
    }

    /// `ElementInternals.setFormValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setFormValue", throws))]
    pub fn set_form_value(
        &self,
        value: Option<FileOrStringOrFormData>,
    ) -> Result<(), NotSupportedError> {
        let _ = value;
        match self.absent {}
    }

    /// `ElementInternals.setFormValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setFormValue", throws))]
    pub fn set_form_value_with_state(
        &self,
        value: Option<FileOrStringOrFormData>,
        state: Option<FileOrStringOrFormData>,
    ) -> Result<(), NotSupportedError> {
        let _ = (value, state);
        match self.absent {}
    }

    /// `ElementInternals.form`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "form"))]
    pub fn form(&self) -> Option<HtmlFormElement> {
        match self.absent {}
    }

    /// `ElementInternals.setValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setValidity", throws))]
    pub fn set_validity(&self) -> Result<(), ElementInternalsSetValidityError> {
        match self.absent {}
    }

    /// `ElementInternals.setValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setValidity", throws))]
    pub fn set_validity_with_flags(
        &self,
        flags: &ValidityStateFlags,
    ) -> Result<(), ElementInternalsSetValidityError> {
        let _ = flags;
        match self.absent {}
    }

    /// `ElementInternals.setValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setValidity", throws))]
    pub fn set_validity_with_flags_and_message(
        &self,
        flags: &ValidityStateFlags,
        message: &str,
    ) -> Result<(), ElementInternalsSetValidityError> {
        let _ = (flags, message);
        match self.absent {}
    }

    /// `ElementInternals.setValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setValidity", throws))]
    pub fn set_validity_with_flags_and_message_and_anchor(
        &self,
        flags: &ValidityStateFlags,
        message: &str,
        anchor: &HtmlElement,
    ) -> Result<(), ElementInternalsSetValidityError> {
        let _ = (flags, message, anchor);
        match self.absent {}
    }

    /// `ElementInternals.willValidate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "willValidate"))]
    pub fn will_validate(&self) -> bool {
        match self.absent {}
    }

    /// `ElementInternals.validity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "validity"))]
    pub fn validity(&self) -> ValidityState {
        match self.absent {}
    }
}

impl ElementInternals {
    /// `ElementInternals.validationMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "validationMessage", throws))]
    pub fn validation_message(&self) -> Result<String, NotSupportedError> {
        match self.absent {}
    }

    /// `ElementInternals.checkValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "checkValidity", throws))]
    pub fn check_validity(&self) -> Result<bool, NotSupportedError> {
        match self.absent {}
    }

    /// `ElementInternals.reportValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reportValidity", throws))]
    pub fn report_validity(&self) -> Result<bool, NotSupportedError> {
        match self.absent {}
    }

    /// `ElementInternals.labels`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "labels"))]
    pub fn labels(&self) -> NodeList {
        match self.absent {}
    }

    /// `ElementInternals.states`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ElementInternals.states`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "states"))]
    pub fn states(
        &self,
        feature: crate::web::sys::features::ElementInternalsStates,
    ) -> CustomStateSet {
        let _ = feature;
        match self.absent {}
    }
}

/// `CustomStateSet`: [MDN](https://developer.mozilla.org/docs/Web/API/CustomStateSet).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CustomStateSet`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CustomStateSet"))]
pub struct CustomStateSet {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for CustomStateSet {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CustomStateSet {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CustomStateSet {}

impl Handle for CustomStateSet {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CustomStateSet {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CustomStateSet"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
