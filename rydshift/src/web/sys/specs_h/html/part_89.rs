// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlTextAreaElement {
    /// `HTMLTextAreaElement.required`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "required"))]
    pub fn set_required(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.rows`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rows"))]
    pub fn rows(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.rows`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "rows"))]
    pub fn set_rows(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.wrap`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "wrap"))]
    pub fn wrap(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.wrap`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "wrap"))]
    pub fn set_wrap(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.defaultValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "defaultValue", throws))]
    pub fn default_value(&self) -> Result<String, JsError> {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.defaultValue`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "defaultValue", throws))]
    pub fn set_default_value(&self, value: &str) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "value"))]
    pub fn value(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "value"))]
    pub fn set_value(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlTextAreaElement {
    /// `HTMLTextAreaElement.textLength`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "textLength"))]
    pub fn text_length(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.willValidate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "willValidate"))]
    pub fn will_validate(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.validity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "validity"))]
    pub fn validity(&self) -> ValidityState {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.validationMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "validationMessage"))]
    pub fn validation_message(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.checkValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "checkValidity"))]
    pub fn check_validity(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.reportValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reportValidity"))]
    pub fn report_validity(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.setCustomValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setCustomValidity"))]
    pub fn set_custom_validity(&self, error: &str) {
        let _ = error;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.labels`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "labels"))]
    pub fn labels(&self) -> NodeList {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.select`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "select"))]
    pub fn select(&self) {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.selectionStart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "selectionStart"))]
    pub fn selection_start(&self) -> u32 {
        match self.absent {}
    }
}
