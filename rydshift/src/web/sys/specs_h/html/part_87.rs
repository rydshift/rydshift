// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlOptionElement {
    /// `HTMLOptionElement.disabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "disabled"))]
    pub fn disabled(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLOptionElement.disabled`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "disabled"))]
    pub fn set_disabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLOptionElement.form`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "form"))]
    pub fn form(&self) -> Option<HtmlFormElement> {
        match self.absent {}
    }

    /// `HTMLOptionElement.label`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `HTMLOptionElement.label`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLOptionElement.defaultSelected`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "defaultSelected"))]
    pub fn default_selected(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLOptionElement.defaultSelected`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "defaultSelected"))]
    pub fn set_default_selected(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLOptionElement.selected`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "selected"))]
    pub fn selected(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLOptionElement.selected`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "selected", throws))]
    pub fn set_selected(&self, value: bool) -> Result<(), HtmlOptionElementSetSelectedError> {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLOptionElement.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "value"))]
    pub fn value(&self) -> String {
        match self.absent {}
    }
}

impl HtmlOptionElement {
    /// `HTMLOptionElement.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "value"))]
    pub fn set_value(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLOptionElement.text`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "text"))]
    pub fn text(&self) -> String {
        match self.absent {}
    }

    /// `HTMLOptionElement.text`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "text"))]
    pub fn set_text(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLOptionElement.index`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "index"))]
    pub fn index(&self) -> i32 {
        match self.absent {}
    }
}

/// `HTMLTextAreaElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLTextAreaElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLTextAreaElement"))]
pub struct HtmlTextAreaElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlTextAreaElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlTextAreaElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlTextAreaElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlTextAreaElement {}

impl Handle for HtmlTextAreaElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlTextAreaElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLTextAreaElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
