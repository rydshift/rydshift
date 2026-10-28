// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close", throws))]
    pub fn close(&self) -> Result<(), InvalidStateError> {
        match self.absent {}
    }

    /// `Document.write`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.write`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "write", variadic))]
    pub fn write(
        &self,
        feature: crate::web::sys::features::DocumentWrite,
        text: &[TrustedHtmlOrString],
    ) {
        let _ = (feature, text);
        match self.absent {}
    }

    /// `Document.writeln`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.writeln`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "writeln", variadic))]
    pub fn writeln(
        &self,
        feature: crate::web::sys::features::DocumentWriteln,
        text: &[TrustedHtmlOrString],
    ) {
        let _ = (feature, text);
        match self.absent {}
    }

    /// `Document.hasFocus`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "hasFocus", throws))]
    pub fn has_focus(&self) -> Result<bool, JsError> {
        match self.absent {}
    }

    /// `Document.designMode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "designMode"))]
    pub fn design_mode(&self) -> String {
        match self.absent {}
    }

    /// `Document.designMode`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "designMode"))]
    pub fn set_design_mode(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.execCommand`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.execCommand`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "execCommand"))]
    pub fn exec_command(
        &self,
        feature: crate::web::sys::features::DocumentExecCommand,
        command_id: &str,
    ) -> bool {
        let _ = (feature, command_id);
        match self.absent {}
    }

    /// `Document.execCommand`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.execCommand`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "execCommand"))]
    pub fn exec_command_with_show_ui(
        &self,
        feature: crate::web::sys::features::DocumentExecCommand,
        command_id: &str,
        show_ui: bool,
    ) -> bool {
        let _ = (feature, command_id, show_ui);
        match self.absent {}
    }

    /// `Document.execCommand`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.execCommand`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "execCommand"))]
    pub fn exec_command_with_show_ui_and_value(
        &self,
        feature: crate::web::sys::features::DocumentExecCommand,
        command_id: &str,
        show_ui: bool,
        value: &str,
    ) -> bool {
        let _ = (feature, command_id, show_ui, value);
        match self.absent {}
    }

    /// `Document.queryCommandEnabled`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.queryCommandEnabled`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "queryCommandEnabled"))]
    pub fn query_command_enabled(
        &self,
        feature: crate::web::sys::features::DocumentQueryCommandEnabled,
        command_id: &str,
    ) -> bool {
        let _ = (feature, command_id);
        match self.absent {}
    }
}
