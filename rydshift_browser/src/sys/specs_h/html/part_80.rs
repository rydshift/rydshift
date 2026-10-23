// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlButtonElement {
    /// `HTMLButtonElement.command`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLButtonElement.command`).
    #[cfg_attr(rydshift, rydshift::host(getter = "command"))]
    pub fn command(&self, feature: crate::features::HtmlButtonElementCommand) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLButtonElement.command`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLButtonElement.command`).
    #[cfg_attr(rydshift, rydshift::host(setter = "command"))]
    pub fn set_command(&self, feature: crate::features::HtmlButtonElementCommand, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLButtonElement.commandForElement`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLButtonElement.commandForElement`).
    #[cfg_attr(rydshift, rydshift::host(getter = "commandForElement"))]
    pub fn command_for_element(
        &self,
        feature: crate::features::HtmlButtonElementCommandForElement,
    ) -> Option<Element> {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLButtonElement.commandForElement`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLButtonElement.commandForElement`).
    #[cfg_attr(rydshift, rydshift::host(setter = "commandForElement"))]
    pub fn set_command_for_element(
        &self,
        feature: crate::features::HtmlButtonElementCommandForElement,
        value: Option<&Element>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLButtonElement.disabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "disabled"))]
    pub fn disabled(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLButtonElement.disabled`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "disabled"))]
    pub fn set_disabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLButtonElement.form`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "form"))]
    pub fn form(&self) -> Option<HtmlFormElement> {
        match self.absent {}
    }

    /// `HTMLButtonElement.formAction`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "formAction"))]
    pub fn form_action(&self) -> String {
        match self.absent {}
    }

    /// `HTMLButtonElement.formAction`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "formAction"))]
    pub fn set_form_action(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLButtonElement.formEnctype`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "formEnctype"))]
    pub fn form_enctype(&self) -> String {
        match self.absent {}
    }
}

impl HtmlButtonElement {
    /// `HTMLButtonElement.formEnctype`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "formEnctype"))]
    pub fn set_form_enctype(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLButtonElement.formMethod`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "formMethod"))]
    pub fn form_method(&self) -> String {
        match self.absent {}
    }

    /// `HTMLButtonElement.formMethod`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "formMethod"))]
    pub fn set_form_method(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLButtonElement.formNoValidate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "formNoValidate"))]
    pub fn form_no_validate(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLButtonElement.formNoValidate`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "formNoValidate"))]
    pub fn set_form_no_validate(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLButtonElement.formTarget`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "formTarget"))]
    pub fn form_target(&self) -> String {
        match self.absent {}
    }

    /// `HTMLButtonElement.formTarget`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "formTarget"))]
    pub fn set_form_target(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLButtonElement.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `HTMLButtonElement.name`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "name"))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLButtonElement.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }
}
