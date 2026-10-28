// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlElement {
    /// `HTMLElement.isContentEditable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isContentEditable"))]
    pub fn is_content_editable(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLElement.inputMode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "inputMode"))]
    pub fn input_mode(&self) -> String {
        match self.absent {}
    }

    /// `HTMLElement.inputMode`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "inputMode"))]
    pub fn set_input_mode(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.dataset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "dataset"))]
    pub fn dataset(&self) -> DomStringMap {
        match self.absent {}
    }

    /// `HTMLElement.nonce`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "nonce"))]
    pub fn nonce(&self) -> String {
        match self.absent {}
    }

    /// `HTMLElement.nonce`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "nonce"))]
    pub fn set_nonce(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.autofocus`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "autofocus"))]
    pub fn autofocus(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLElement.autofocus`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "autofocus", throws))]
    pub fn set_autofocus(&self, value: bool) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.tabIndex`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "tabIndex"))]
    pub fn tab_index(&self) -> i32 {
        match self.absent {}
    }

    /// `HTMLElement.tabIndex`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "tabIndex"))]
    pub fn set_tab_index(&self, value: i32) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlElement {
    /// `HTMLElement.focus`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "focus"))]
    pub fn focus(&self) {
        match self.absent {}
    }

    /// `HTMLElement.focus`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "focus"))]
    pub fn focus_with_options(&self, options: &FocusOptions) {
        let _ = options;
        match self.absent {}
    }

    /// `HTMLElement.blur`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "blur", throws))]
    pub fn blur(&self) -> Result<(), JsError> {
        match self.absent {}
    }
}

/// `HTMLUnknownElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLUnknownElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLUnknownElement"))]
pub struct HtmlUnknownElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlUnknownElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlUnknownElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlUnknownElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlUnknownElement {}

impl Handle for HtmlUnknownElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlUnknownElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLUnknownElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `DOMStringMap`: [MDN](https://developer.mozilla.org/docs/Web/API/DOMStringMap).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DOMStringMap"))]
pub struct DomStringMap {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for DomStringMap {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DomStringMap {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DomStringMap {}

impl Handle for DomStringMap {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DomStringMap {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DOMStringMap"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
