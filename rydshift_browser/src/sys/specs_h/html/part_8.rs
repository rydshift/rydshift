// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.queryCommandIndeterm`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.queryCommandIndeterm`).
    #[cfg_attr(rydshift, rydshift::host(method = "queryCommandIndeterm"))]
    pub fn query_command_indeterm(
        &self,
        feature: crate::features::DocumentQueryCommandIndeterm,
        command_id: &str,
    ) -> bool {
        let _ = (feature, command_id);
        match self.absent {}
    }

    /// `Document.queryCommandState`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.queryCommandState`).
    #[cfg_attr(rydshift, rydshift::host(method = "queryCommandState"))]
    pub fn query_command_state(
        &self,
        feature: crate::features::DocumentQueryCommandState,
        command_id: &str,
    ) -> bool {
        let _ = (feature, command_id);
        match self.absent {}
    }

    /// `Document.queryCommandSupported`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.queryCommandSupported`).
    #[cfg_attr(rydshift, rydshift::host(method = "queryCommandSupported"))]
    pub fn query_command_supported(
        &self,
        feature: crate::features::DocumentQueryCommandSupported,
        command_id: &str,
    ) -> bool {
        let _ = (feature, command_id);
        match self.absent {}
    }

    /// `Document.queryCommandValue`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.queryCommandValue`).
    #[cfg_attr(rydshift, rydshift::host(method = "queryCommandValue"))]
    pub fn query_command_value(
        &self,
        feature: crate::features::DocumentQueryCommandValue,
        command_id: &str,
    ) -> String {
        let _ = (feature, command_id);
        match self.absent {}
    }

    /// `Document.hidden`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "hidden"))]
    pub fn hidden(&self) -> bool {
        match self.absent {}
    }

    /// `Document.visibilityState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "visibilityState"))]
    pub fn visibility_state(&self) -> DocumentVisibilityState {
        match self.absent {}
    }

    /// `Document.onreadystatechange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onreadystatechange"))]
    pub fn onreadystatechange(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onreadystatechange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onreadystatechange"))]
    pub fn set_onreadystatechange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onvisibilitychange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onvisibilitychange"))]
    pub fn onvisibilitychange(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onvisibilitychange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onvisibilitychange"))]
    pub fn set_onvisibilitychange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
