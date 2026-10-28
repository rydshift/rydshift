// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.onstorage`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onstorage"))]
    pub fn set_onstorage(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onunhandledrejection`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onunhandledrejection"))]
    pub fn onunhandledrejection(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onunhandledrejection`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onunhandledrejection"))]
    pub fn set_onunhandledrejection(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onunload`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onunload"))]
    pub fn onunload(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onunload`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onunload"))]
    pub fn set_onunload(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.origin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "origin"))]
    pub fn origin(&self) -> String {
        match self.absent {}
    }

    /// `Window.isSecureContext`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isSecureContext"))]
    pub fn is_secure_context(&self) -> bool {
        match self.absent {}
    }

    /// `Window.crossOriginIsolated`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "crossOriginIsolated"))]
    pub fn cross_origin_isolated(&self) -> bool {
        match self.absent {}
    }

    /// `Window.reportError`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reportError"))]
    pub fn report_error(&self, e: &JsValue) {
        let _ = e;
        match self.absent {}
    }

    /// `Window.btoa`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "btoa", throws))]
    pub fn btoa(&self, data: &str) -> Result<String, JsError> {
        let _ = data;
        match self.absent {}
    }
}

impl Window {
    /// `Window.atob`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "atob", throws))]
    pub fn atob(&self, data: &str) -> Result<String, InvalidCharacterError> {
        let _ = data;
        match self.absent {}
    }

    /// `Window.setTimeout`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setTimeout", throws))]
    pub fn set_timeout(&self, handler: TimerHandler) -> Result<i32, JsError> {
        let _ = handler;
        match self.absent {}
    }

    /// `Window.setTimeout`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setTimeout", throws))]
    pub fn set_timeout_with_timeout(
        &self,
        handler: TimerHandler,
        timeout: i32,
    ) -> Result<i32, JsError> {
        let _ = (handler, timeout);
        match self.absent {}
    }

    /// `Window.setTimeout`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setTimeout", throws, variadic))]
    pub fn set_timeout_with_timeout_and_arguments(
        &self,
        handler: TimerHandler,
        timeout: i32,
        arguments: &[JsValue],
    ) -> Result<i32, JsError> {
        let _ = (handler, timeout, arguments);
        match self.absent {}
    }

    /// `Window.clearTimeout`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearTimeout"))]
    pub fn clear_timeout(&self) {
        match self.absent {}
    }

    /// `Window.clearTimeout`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearTimeout"))]
    pub fn clear_timeout_with_id(&self, id: i32) {
        let _ = id;
        match self.absent {}
    }

    /// `Window.setInterval`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setInterval", throws))]
    pub fn set_interval(&self, handler: TimerHandler) -> Result<i32, JsError> {
        let _ = handler;
        match self.absent {}
    }

    /// `Window.setInterval`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setInterval", throws))]
    pub fn set_interval_with_timeout(
        &self,
        handler: TimerHandler,
        timeout: i32,
    ) -> Result<i32, JsError> {
        let _ = (handler, timeout);
        match self.absent {}
    }

    /// `Window.setInterval`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setInterval", throws, variadic))]
    pub fn set_interval_with_timeout_and_arguments(
        &self,
        handler: TimerHandler,
        timeout: i32,
        arguments: &[JsValue],
    ) -> Result<i32, JsError> {
        let _ = (handler, timeout, arguments);
        match self.absent {}
    }

    /// `Window.clearInterval`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearInterval"))]
    pub fn clear_interval(&self) {
        match self.absent {}
    }
}
