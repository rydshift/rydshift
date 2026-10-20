// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlFormElement {
    /// `HTMLFormElement.relList`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "relList"))]
    pub fn rel_list(&self) -> DomTokenList {
        match self.absent {}
    }

    /// `HTMLFormElement.elements`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "elements"))]
    pub fn elements(&self) -> HtmlFormControlsCollection {
        match self.absent {}
    }

    /// `HTMLFormElement.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLFormElement.submit`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "submit", throws))]
    pub fn submit(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `HTMLFormElement.requestSubmit`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "requestSubmit", throws))]
    pub fn request_submit(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `HTMLFormElement.requestSubmit`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "requestSubmit", throws))]
    pub fn request_submit_with_submitter(
        &self,
        submitter: Option<&HtmlElement>,
    ) -> Result<(), JsError> {
        let _ = submitter;
        match self.absent {}
    }

    /// `HTMLFormElement.reset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "reset"))]
    pub fn reset(&self) {
        match self.absent {}
    }

    /// `HTMLFormElement.checkValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "checkValidity"))]
    pub fn check_validity(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLFormElement.reportValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "reportValidity"))]
    pub fn report_validity(&self) -> bool {
        match self.absent {}
    }
}

/// `HTMLLabelElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLLabelElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLLabelElement"))]
pub struct HtmlLabelElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlLabelElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlLabelElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlLabelElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlLabelElement {}

impl Handle for HtmlLabelElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlLabelElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLLabelElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlLabelElement {
    /// `HTMLLabelElement.form`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "form"))]
    pub fn form(&self) -> Option<HtmlFormElement> {
        match self.absent {}
    }

    /// `HTMLLabelElement.htmlFor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "htmlFor"))]
    pub fn html_for(&self) -> String {
        match self.absent {}
    }

    /// `HTMLLabelElement.htmlFor`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "htmlFor"))]
    pub fn set_html_for(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLLabelElement.control`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "control"))]
    pub fn control(&self) -> Option<HtmlElement> {
        match self.absent {}
    }
}

/// `HTMLInputElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLInputElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLInputElement"))]
pub struct HtmlInputElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlInputElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlInputElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlInputElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlInputElement {}

impl Handle for HtmlInputElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlInputElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLInputElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
