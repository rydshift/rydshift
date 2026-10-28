// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.embeds`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "embeds"))]
    pub fn embeds(&self) -> HtmlCollection {
        match self.absent {}
    }

    /// `Document.plugins`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "plugins"))]
    pub fn plugins(&self) -> HtmlCollection {
        match self.absent {}
    }

    /// `Document.links`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "links"))]
    pub fn links(&self) -> HtmlCollection {
        match self.absent {}
    }

    /// `Document.forms`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "forms"))]
    pub fn forms(&self) -> HtmlCollection {
        match self.absent {}
    }

    /// `Document.scripts`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "scripts"))]
    pub fn scripts(&self) -> HtmlCollection {
        match self.absent {}
    }

    /// `Document.getElementsByName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(method = "getElementsByName"))]
    pub fn get_elements_by_name(&self, element_name: &str) -> NodeList {
        let _ = element_name;
        match self.absent {}
    }

    /// `Document.currentScript`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "currentScript"))]
    pub fn current_script(&self) -> Option<HtmlOrSvgScriptElement> {
        match self.absent {}
    }

    /// `Document.open`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(method = "open", throws))]
    pub fn open(&self) -> Result<Document, JsError> {
        match self.absent {}
    }

    /// `Document.open`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(method = "open", throws))]
    pub fn open_with_str(&self, unused_1: &str) -> Result<Document, JsError> {
        let _ = unused_1;
        match self.absent {}
    }

    /// `Document.open`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(method = "open", throws))]
    pub fn open_with_str_and_str(
        &self,
        unused_1: &str,
        unused_2: &str,
    ) -> Result<Document, JsError> {
        let _ = (unused_1, unused_2);
        match self.absent {}
    }
}

impl Document {
    /// `Document.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(method = "close", throws))]
    pub fn close(&self) -> Result<(), InvalidStateError> {
        match self.absent {}
    }

    /// `Document.write`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.write`).
    #[cfg_attr(rydshift, rydshift::web(method = "write", variadic))]
    pub fn write(&self, feature: crate::features::DocumentWrite, text: &[TrustedHtmlOrString]) {
        let _ = (feature, text);
        match self.absent {}
    }

    /// `Document.writeln`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.writeln`).
    #[cfg_attr(rydshift, rydshift::web(method = "writeln", variadic))]
    pub fn writeln(&self, feature: crate::features::DocumentWriteln, text: &[TrustedHtmlOrString]) {
        let _ = (feature, text);
        match self.absent {}
    }

    /// `Document.hasFocus`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(method = "hasFocus", throws))]
    pub fn has_focus(&self) -> Result<bool, JsError> {
        match self.absent {}
    }

    /// `Document.designMode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "designMode"))]
    pub fn design_mode(&self) -> String {
        match self.absent {}
    }

    /// `Document.designMode`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(setter = "designMode"))]
    pub fn set_design_mode(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.execCommand`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.execCommand`).
    #[cfg_attr(rydshift, rydshift::web(method = "execCommand"))]
    pub fn exec_command(
        &self,
        feature: crate::features::DocumentExecCommand,
        command_id: &str,
    ) -> bool {
        let _ = (feature, command_id);
        match self.absent {}
    }

    /// `Document.execCommand`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.execCommand`).
    #[cfg_attr(rydshift, rydshift::web(method = "execCommand"))]
    pub fn exec_command_with_show_ui(
        &self,
        feature: crate::features::DocumentExecCommand,
        command_id: &str,
        show_ui: bool,
    ) -> bool {
        let _ = (feature, command_id, show_ui);
        match self.absent {}
    }

    /// `Document.execCommand`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.execCommand`).
    #[cfg_attr(rydshift, rydshift::web(method = "execCommand"))]
    pub fn exec_command_with_show_ui_and_value(
        &self,
        feature: crate::features::DocumentExecCommand,
        command_id: &str,
        show_ui: bool,
        value: &str,
    ) -> bool {
        let _ = (feature, command_id, show_ui, value);
        match self.absent {}
    }

    /// `Document.queryCommandEnabled`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.queryCommandEnabled`).
    #[cfg_attr(rydshift, rydshift::web(method = "queryCommandEnabled"))]
    pub fn query_command_enabled(
        &self,
        feature: crate::features::DocumentQueryCommandEnabled,
        command_id: &str,
    ) -> bool {
        let _ = (feature, command_id);
        match self.absent {}
    }
}
