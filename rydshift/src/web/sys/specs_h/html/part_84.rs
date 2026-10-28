// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlSelectElement {
    /// `HTMLSelectElement.autocomplete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "autocomplete"))]
    pub fn autocomplete(&self) -> String {
        match self.absent {}
    }

    /// `HTMLSelectElement.autocomplete`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "autocomplete"))]
    pub fn set_autocomplete(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLSelectElement.disabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "disabled"))]
    pub fn disabled(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLSelectElement.disabled`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "disabled"))]
    pub fn set_disabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLSelectElement.form`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "form"))]
    pub fn form(&self) -> Option<HtmlFormElement> {
        match self.absent {}
    }

    /// `HTMLSelectElement.multiple`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "multiple"))]
    pub fn multiple(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLSelectElement.multiple`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "multiple"))]
    pub fn set_multiple(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLSelectElement.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `HTMLSelectElement.name`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "name"))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLSelectElement.required`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "required"))]
    pub fn required(&self) -> bool {
        match self.absent {}
    }
}

impl HtmlSelectElement {
    /// `HTMLSelectElement.required`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "required"))]
    pub fn set_required(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLSelectElement.size`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLSelectElement.size`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "size"))]
    pub fn set_size(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLSelectElement.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `HTMLSelectElement.options`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "options"))]
    pub fn options(&self) -> HtmlOptionsCollection {
        match self.absent {}
    }

    /// `HTMLSelectElement.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLSelectElement.length`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "length"))]
    pub fn set_length(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLSelectElement.item`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "item"))]
    pub fn item(&self, index: u32) -> Option<HtmlOptionElement> {
        let _ = index;
        match self.absent {}
    }

    /// `HTMLSelectElement.namedItem`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "namedItem"))]
    pub fn named_item(&self, name: &str) -> Option<HtmlOptionElement> {
        let _ = name;
        match self.absent {}
    }

    /// `HTMLSelectElement.add`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "add", throws))]
    pub fn add(&self, element: HtmlOptionElementOrHtmlOptGroupElement) -> Result<(), JsError> {
        let _ = element;
        match self.absent {}
    }
}
