// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlInputElement {
    /// `HTMLInputElement.files`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "files"))]
    pub fn set_files(&self, value: Option<&FileList>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.formAction`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "formAction"))]
    pub fn form_action(&self) -> String {
        match self.absent {}
    }

    /// `HTMLInputElement.formAction`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "formAction"))]
    pub fn set_form_action(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.formEnctype`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "formEnctype"))]
    pub fn form_enctype(&self) -> String {
        match self.absent {}
    }

    /// `HTMLInputElement.formEnctype`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "formEnctype"))]
    pub fn set_form_enctype(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.formMethod`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "formMethod"))]
    pub fn form_method(&self) -> String {
        match self.absent {}
    }

    /// `HTMLInputElement.formMethod`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "formMethod"))]
    pub fn set_form_method(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.formNoValidate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "formNoValidate"))]
    pub fn form_no_validate(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLInputElement.formNoValidate`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "formNoValidate"))]
    pub fn set_form_no_validate(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.formTarget`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "formTarget"))]
    pub fn form_target(&self) -> String {
        match self.absent {}
    }
}

impl HtmlInputElement {
    /// `HTMLInputElement.formTarget`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "formTarget"))]
    pub fn set_form_target(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "height"))]
    pub fn height(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLInputElement.height`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "height"))]
    pub fn set_height(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.indeterminate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "indeterminate"))]
    pub fn indeterminate(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLInputElement.indeterminate`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "indeterminate"))]
    pub fn set_indeterminate(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.list`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "list"))]
    pub fn list(&self) -> Option<HtmlDataListElement> {
        match self.absent {}
    }

    /// `HTMLInputElement.max`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "max"))]
    pub fn max(&self) -> String {
        match self.absent {}
    }

    /// `HTMLInputElement.max`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "max"))]
    pub fn set_max(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.maxLength`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "maxLength"))]
    pub fn max_length(&self) -> i32 {
        match self.absent {}
    }

    /// `HTMLInputElement.maxLength`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "maxLength"))]
    pub fn set_max_length(&self, value: i32) {
        let _ = value;
        match self.absent {}
    }
}
