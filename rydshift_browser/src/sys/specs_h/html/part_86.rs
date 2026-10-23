// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlTextAreaElement {
    /// `HTMLTextAreaElement.maxLength`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "maxLength"))]
    pub fn set_max_length(&self, value: i32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.minLength`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "minLength"))]
    pub fn min_length(&self) -> i32 {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.minLength`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "minLength"))]
    pub fn set_min_length(&self, value: i32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.name`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "name"))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.placeholder`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "placeholder"))]
    pub fn placeholder(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.placeholder`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "placeholder"))]
    pub fn set_placeholder(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.readOnly`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "readOnly"))]
    pub fn read_only(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.readOnly`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "readOnly"))]
    pub fn set_read_only(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.required`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "required"))]
    pub fn required(&self) -> bool {
        match self.absent {}
    }
}

impl HtmlTextAreaElement {
    /// `HTMLTextAreaElement.required`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "required"))]
    pub fn set_required(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.rows`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "rows"))]
    pub fn rows(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.rows`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "rows"))]
    pub fn set_rows(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.wrap`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "wrap"))]
    pub fn wrap(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.wrap`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "wrap"))]
    pub fn set_wrap(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.defaultValue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "defaultValue", throws))]
    pub fn default_value(&self) -> Result<String, JsError> {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.defaultValue`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "defaultValue", throws))]
    pub fn set_default_value(&self, value: &str) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "value"))]
    pub fn value(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.value`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "value"))]
    pub fn set_value(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
