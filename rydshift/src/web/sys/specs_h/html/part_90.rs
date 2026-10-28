// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlTextAreaElement {
    /// `HTMLTextAreaElement.selectionStart`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "selectionStart"))]
    pub fn set_selection_start(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.selectionEnd`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "selectionEnd"))]
    pub fn selection_end(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.selectionEnd`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "selectionEnd"))]
    pub fn set_selection_end(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.selectionDirection`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "selectionDirection"))]
    pub fn selection_direction(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.selectionDirection`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "selectionDirection"))]
    pub fn set_selection_direction(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.setRangeText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setRangeText", throws))]
    pub fn set_range_text_with_str(
        &self,
        replacement: &str,
    ) -> Result<(), HtmlTextAreaElementSetRangeTextError> {
        let _ = replacement;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.setRangeText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setRangeText", throws))]
    pub fn set_range_text_with_str_and_unsigned_long_and_unsigned_long(
        &self,
        replacement: &str,
        start: u32,
        end: u32,
    ) -> Result<(), HtmlTextAreaElementSetRangeTextError> {
        let _ = (replacement, start, end);
        match self.absent {}
    }

    /// `HTMLTextAreaElement.setRangeText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setRangeText", throws))]
    pub fn set_range_text_with_str_and_unsigned_long_and_unsigned_long_and_selection_mode(
        &self,
        replacement: &str,
        start: u32,
        end: u32,
        selection_mode: SelectionMode,
    ) -> Result<(), HtmlTextAreaElementSetRangeTextError> {
        let _ = (replacement, start, end, selection_mode);
        match self.absent {}
    }

    /// `HTMLTextAreaElement.setSelectionRange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setSelectionRange", throws))]
    pub fn set_selection_range(&self, start: u32, end: u32) -> Result<(), InvalidStateError> {
        let _ = (start, end);
        match self.absent {}
    }

    /// `HTMLTextAreaElement.setSelectionRange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setSelectionRange", throws))]
    pub fn set_selection_range_with_direction(
        &self,
        start: u32,
        end: u32,
        direction: &str,
    ) -> Result<(), InvalidStateError> {
        let _ = (start, end, direction);
        match self.absent {}
    }
}

/// `HTMLOutputElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLOutputElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLOutputElement"))]
pub struct HtmlOutputElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlOutputElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlOutputElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlOutputElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlOutputElement {}

impl Handle for HtmlOutputElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlOutputElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLOutputElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
