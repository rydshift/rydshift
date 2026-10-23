// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlOptionElement {
    /// `HTMLOptionElement.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "value"))]
    pub fn set_value(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLOptionElement.text`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "text"))]
    pub fn text(&self) -> String {
        match self.absent {}
    }

    /// `HTMLOptionElement.text`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "text"))]
    pub fn set_text(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLOptionElement.index`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "index"))]
    pub fn index(&self) -> i32 {
        match self.absent {}
    }
}

/// `HTMLTextAreaElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLTextAreaElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLTextAreaElement"))]
pub struct HtmlTextAreaElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlTextAreaElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlTextAreaElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlTextAreaElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlTextAreaElement {}

impl Handle for HtmlTextAreaElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlTextAreaElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLTextAreaElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlTextAreaElement {
    /// `HTMLTextAreaElement.autocomplete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "autocomplete"))]
    pub fn autocomplete(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.autocomplete`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "autocomplete"))]
    pub fn set_autocomplete(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.cols`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "cols"))]
    pub fn cols(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.cols`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "cols"))]
    pub fn set_cols(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.dirName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "dirName"))]
    pub fn dir_name(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.dirName`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "dirName"))]
    pub fn set_dir_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.disabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "disabled"))]
    pub fn disabled(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.disabled`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "disabled"))]
    pub fn set_disabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.form`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "form"))]
    pub fn form(&self) -> Option<HtmlFormElement> {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.maxLength`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "maxLength"))]
    pub fn max_length(&self) -> i32 {
        match self.absent {}
    }
}
