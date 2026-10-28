// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.scrollbars`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scrollbars", throws))]
    pub fn scrollbars(&self) -> Result<BarProp, JsError> {
        match self.absent {}
    }

    /// `Window.statusbar`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "statusbar", throws))]
    pub fn statusbar(&self) -> Result<BarProp, JsError> {
        match self.absent {}
    }

    /// `Window.toolbar`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "toolbar", throws))]
    pub fn toolbar(&self) -> Result<BarProp, JsError> {
        match self.absent {}
    }

    /// `Window.status`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.status`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "status", throws))]
    pub fn status(&self) -> Result<String, JsError> {
        match self.absent {}
    }

    /// `Window.status`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.status`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "status", throws))]
    pub fn set_status(&self, value: &str) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `Window.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close", throws))]
    pub fn close(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `Window.closed`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "closed", throws))]
    pub fn closed(&self) -> Result<bool, JsError> {
        match self.absent {}
    }

    /// `Window.stop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stop", throws))]
    pub fn stop(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `Window.focus`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "focus"))]
    pub fn focus(&self) {
        match self.absent {}
    }

    /// `Window.blur`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.blur`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "blur", throws))]
    pub fn blur(&self) -> Result<(), JsError> {
        match self.absent {}
    }
}

impl Window {
    /// `Window.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `Window.opener`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "opener"))]
    pub fn opener(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.opener`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "opener"))]
    pub fn set_opener(&self, value: &JsValue) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.frameElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "frameElement"))]
    pub fn frame_element(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `Window.navigator`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "navigator"))]
    pub fn navigator(&self) -> Navigator {
        match self.absent {}
    }

    /// `Window.originAgentCluster`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.originAgentCluster`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "originAgentCluster"))]
    pub fn origin_agent_cluster(
        &self,
        feature: crate::web::sys::features::WindowOriginAgentCluster,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.alert`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "alert"))]
    pub fn alert(&self) {
        match self.absent {}
    }

    /// `Window.alert`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "alert"))]
    pub fn alert_with_str(&self, message: &str) {
        let _ = message;
        match self.absent {}
    }

    /// `Window.confirm`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "confirm"))]
    pub fn confirm(&self) -> bool {
        match self.absent {}
    }

    /// `Window.confirm`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "confirm"))]
    pub fn confirm_with_message(&self, message: &str) -> bool {
        let _ = message;
        match self.absent {}
    }
}
