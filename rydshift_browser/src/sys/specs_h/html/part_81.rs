// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlInputElement {
    /// `HTMLInputElement.validationMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "validationMessage"))]
    pub fn validation_message(&self) -> String {
        match self.absent {}
    }

    /// `HTMLInputElement.checkValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "checkValidity"))]
    pub fn check_validity(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLInputElement.reportValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "reportValidity"))]
    pub fn report_validity(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLInputElement.setCustomValidity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setCustomValidity"))]
    pub fn set_custom_validity(&self, error: &str) {
        let _ = error;
        match self.absent {}
    }

    /// `HTMLInputElement.labels`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "labels"))]
    pub fn labels(&self) -> Option<NodeList> {
        match self.absent {}
    }

    /// `HTMLInputElement.select`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "select"))]
    pub fn select(&self) {
        match self.absent {}
    }

    /// `HTMLInputElement.selectionStart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "selectionStart"))]
    pub fn selection_start(&self) -> Option<u32> {
        match self.absent {}
    }

    /// `HTMLInputElement.selectionStart`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "selectionStart"))]
    pub fn set_selection_start(&self, value: Option<u32>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.selectionEnd`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "selectionEnd"))]
    pub fn selection_end(&self) -> Option<u32> {
        match self.absent {}
    }

    /// `HTMLInputElement.selectionEnd`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "selectionEnd"))]
    pub fn set_selection_end(&self, value: Option<u32>) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlInputElement {
    /// `HTMLInputElement.selectionDirection`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "selectionDirection"))]
    pub fn selection_direction(&self) -> Option<String> {
        match self.absent {}
    }

    /// `HTMLInputElement.selectionDirection`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "selectionDirection"))]
    pub fn set_selection_direction(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.setRangeText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setRangeText", throws))]
    pub fn set_range_text_with_str(
        &self,
        replacement: &str,
    ) -> Result<(), HtmlInputElementSetRangeTextError> {
        let _ = replacement;
        match self.absent {}
    }

    /// `HTMLInputElement.setRangeText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setRangeText", throws))]
    pub fn set_range_text_with_str_and_unsigned_long_and_unsigned_long(
        &self,
        replacement: &str,
        start: u32,
        end: u32,
    ) -> Result<(), HtmlInputElementSetRangeTextError> {
        let _ = (replacement, start, end);
        match self.absent {}
    }

    /// `HTMLInputElement.setRangeText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setRangeText", throws))]
    pub fn set_range_text_with_str_and_unsigned_long_and_unsigned_long_and_selection_mode(
        &self,
        replacement: &str,
        start: u32,
        end: u32,
        selection_mode: SelectionMode,
    ) -> Result<(), HtmlInputElementSetRangeTextError> {
        let _ = (replacement, start, end, selection_mode);
        match self.absent {}
    }

    /// `HTMLInputElement.setSelectionRange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setSelectionRange", throws))]
    pub fn set_selection_range(&self, start: u32, end: u32) -> Result<(), InvalidStateError> {
        let _ = (start, end);
        match self.absent {}
    }

    /// `HTMLInputElement.setSelectionRange`.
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

    /// `HTMLInputElement.showPicker`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "showPicker", throws))]
    pub fn show_picker(&self) -> Result<(), HtmlInputElementShowPickerError> {
        match self.absent {}
    }

    /// `HTMLInputElement.align`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.align`).
    #[cfg_attr(rydshift, rydshift::host(getter = "align"))]
    pub fn align(&self) -> String {
        match self.absent {}
    }

    /// `HTMLInputElement.align`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.align`).
    #[cfg_attr(rydshift, rydshift::host(setter = "align"))]
    pub fn set_align(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
