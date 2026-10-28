// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLObjectElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLObjectElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::web(interface = "HTMLObjectElement"))]
pub struct HtmlObjectElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlObjectElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlObjectElement {
    #[cfg_attr(rydshift, rydshift::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlObjectElement {
    #[cfg_attr(rydshift, rydshift::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlObjectElement {}

impl Handle for HtmlObjectElement {
    #[cfg_attr(rydshift, rydshift::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlObjectElement {
    #[cfg_attr(rydshift, rydshift::web(instance_of = "HTMLObjectElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlObjectElement {
    /// `HTMLObjectElement.data`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "data"))]
    pub fn data(&self) -> String {
        match self.absent {}
    }

    /// `HTMLObjectElement.data`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "data"))]
    pub fn set_data(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLObjectElement.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `HTMLObjectElement.type`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "type"))]
    pub fn set_type_(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLObjectElement.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `HTMLObjectElement.name`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "name"))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLObjectElement.form`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "form"))]
    pub fn form(&self) -> Option<HtmlFormElement> {
        match self.absent {}
    }

    /// `HTMLObjectElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "width"))]
    pub fn width(&self) -> String {
        match self.absent {}
    }

    /// `HTMLObjectElement.width`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "width"))]
    pub fn set_width(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLObjectElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "height"))]
    pub fn height(&self) -> String {
        match self.absent {}
    }
}

impl HtmlObjectElement {
    /// `HTMLObjectElement.height`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "height"))]
    pub fn set_height(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLObjectElement.contentDocument`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "contentDocument"))]
    pub fn content_document(&self) -> Option<Document> {
        match self.absent {}
    }

    /// `HTMLObjectElement.getSVGDocument`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(method = "getSVGDocument", throws))]
    pub fn get_svg_document(&self) -> Result<Option<Document>, JsError> {
        match self.absent {}
    }

    /// `HTMLObjectElement.willValidate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "willValidate"))]
    pub fn will_validate(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLObjectElement.validity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "validity"))]
    pub fn validity(&self) -> ValidityState {
        match self.absent {}
    }

    /// `HTMLObjectElement.validationMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "validationMessage"))]
    pub fn validation_message(&self) -> String {
        match self.absent {}
    }

    /// `HTMLObjectElement.checkValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(method = "checkValidity"))]
    pub fn check_validity(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLObjectElement.reportValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(method = "reportValidity"))]
    pub fn report_validity(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLObjectElement.setCustomValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(method = "setCustomValidity"))]
    pub fn set_custom_validity(&self, error: &str) {
        let _ = error;
        match self.absent {}
    }

    /// `HTMLObjectElement.align`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.align`).
    #[cfg_attr(rydshift, rydshift::web(getter = "align"))]
    pub fn align(&self) -> String {
        match self.absent {}
    }
}
