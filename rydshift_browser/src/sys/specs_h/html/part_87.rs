// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlTextAreaElement {
    /// `HTMLTextAreaElement.textLength`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "textLength"))]
    pub fn text_length(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.willValidate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "willValidate"))]
    pub fn will_validate(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.validity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "validity"))]
    pub fn validity(&self) -> ValidityState {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.validationMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "validationMessage"))]
    pub fn validation_message(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.checkValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "checkValidity"))]
    pub fn check_validity(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.reportValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "reportValidity"))]
    pub fn report_validity(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.setCustomValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setCustomValidity"))]
    pub fn set_custom_validity(&self, error: &str) {
        let _ = error;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.labels`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "labels"))]
    pub fn labels(&self) -> NodeList {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.select`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "select"))]
    pub fn select(&self) {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.selectionStart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "selectionStart"))]
    pub fn selection_start(&self) -> u32 {
        match self.absent {}
    }
}

impl HtmlTextAreaElement {
    /// `HTMLTextAreaElement.selectionStart`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "selectionStart"))]
    pub fn set_selection_start(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.selectionEnd`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "selectionEnd"))]
    pub fn selection_end(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.selectionEnd`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "selectionEnd"))]
    pub fn set_selection_end(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.selectionDirection`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "selectionDirection"))]
    pub fn selection_direction(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.selectionDirection`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "selectionDirection"))]
    pub fn set_selection_direction(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.setRangeText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setRangeText", throws))]
    pub fn set_range_text_with_str(
        &self,
        replacement: &str,
    ) -> Result<(), HtmlTextAreaElementSetRangeTextError> {
        let _ = replacement;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.setRangeText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setRangeText", throws))]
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
    #[cfg_attr(rydshift, rydshift::host(method = "setRangeText", throws))]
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
    #[cfg_attr(rydshift, rydshift::host(method = "setSelectionRange", throws))]
    pub fn set_selection_range(&self, start: u32, end: u32) -> Result<(), InvalidStateError> {
        let _ = (start, end);
        match self.absent {}
    }

    /// `HTMLTextAreaElement.setSelectionRange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setSelectionRange", throws))]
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
