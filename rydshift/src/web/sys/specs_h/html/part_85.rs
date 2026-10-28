// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlSelectElement {
    /// `HTMLSelectElement.add`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "add", throws))]
    pub fn add_with_before(
        &self,
        element: HtmlOptionElementOrHtmlOptGroupElement,
        before: Option<HtmlElementOrLong>,
    ) -> Result<(), JsError> {
        let _ = (element, before);
        match self.absent {}
    }

    /// `HTMLSelectElement.remove`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "remove"))]
    pub fn remove(&self) {
        match self.absent {}
    }

    /// `HTMLSelectElement.remove`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "remove"))]
    pub fn remove_with_long(&self, index: i32) {
        let _ = index;
        match self.absent {}
    }

    /// `HTMLSelectElement.selectedOptions`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "selectedOptions"))]
    pub fn selected_options(&self) -> HtmlCollection {
        match self.absent {}
    }

    /// `HTMLSelectElement.selectedIndex`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "selectedIndex"))]
    pub fn selected_index(&self) -> i32 {
        match self.absent {}
    }

    /// `HTMLSelectElement.selectedIndex`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "selectedIndex"))]
    pub fn set_selected_index(&self, value: i32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLSelectElement.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "value"))]
    pub fn value(&self) -> String {
        match self.absent {}
    }

    /// `HTMLSelectElement.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "value", throws))]
    pub fn set_value(&self, value: &str) -> Result<(), HtmlSelectElementSetValueError> {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLSelectElement.willValidate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "willValidate"))]
    pub fn will_validate(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLSelectElement.validity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "validity"))]
    pub fn validity(&self) -> ValidityState {
        match self.absent {}
    }
}

impl HtmlSelectElement {
    /// `HTMLSelectElement.validationMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "validationMessage"))]
    pub fn validation_message(&self) -> String {
        match self.absent {}
    }

    /// `HTMLSelectElement.checkValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "checkValidity"))]
    pub fn check_validity(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLSelectElement.reportValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reportValidity"))]
    pub fn report_validity(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLSelectElement.setCustomValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setCustomValidity"))]
    pub fn set_custom_validity(&self, error: &str) {
        let _ = error;
        match self.absent {}
    }

    /// `HTMLSelectElement.showPicker`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.HTMLSelectElement.showPicker`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "showPicker"))]
    pub fn show_picker(&self, feature: crate::web::sys::features::HtmlSelectElementShowPicker) {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLSelectElement.labels`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "labels"))]
    pub fn labels(&self) -> NodeList {
        match self.absent {}
    }
}

/// `HTMLDataListElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLDataListElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLDataListElement"))]
pub struct HtmlDataListElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlDataListElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlDataListElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlDataListElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlDataListElement {}

impl Handle for HtmlDataListElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlDataListElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLDataListElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlDataListElement {
    /// `HTMLDataListElement.options`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "options"))]
    pub fn options(&self) -> HtmlCollection {
        match self.absent {}
    }
}
