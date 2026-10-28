// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlTextAreaElement {
    /// `HTMLTextAreaElement.autocomplete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "autocomplete"))]
    pub fn autocomplete(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.autocomplete`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "autocomplete"))]
    pub fn set_autocomplete(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.cols`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cols"))]
    pub fn cols(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.cols`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "cols"))]
    pub fn set_cols(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.dirName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "dirName"))]
    pub fn dir_name(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.dirName`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "dirName"))]
    pub fn set_dir_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.disabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "disabled"))]
    pub fn disabled(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.disabled`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "disabled"))]
    pub fn set_disabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.form`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "form"))]
    pub fn form(&self) -> Option<HtmlFormElement> {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.maxLength`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxLength"))]
    pub fn max_length(&self) -> i32 {
        match self.absent {}
    }
}

impl HtmlTextAreaElement {
    /// `HTMLTextAreaElement.maxLength`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "maxLength"))]
    pub fn set_max_length(&self, value: i32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.minLength`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "minLength"))]
    pub fn min_length(&self) -> i32 {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.minLength`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "minLength"))]
    pub fn set_min_length(&self, value: i32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.name`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "name"))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.placeholder`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "placeholder"))]
    pub fn placeholder(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.placeholder`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "placeholder"))]
    pub fn set_placeholder(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.readOnly`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "readOnly"))]
    pub fn read_only(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLTextAreaElement.readOnly`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "readOnly"))]
    pub fn set_read_only(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTextAreaElement.required`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "required"))]
    pub fn required(&self) -> bool {
        match self.absent {}
    }
}
