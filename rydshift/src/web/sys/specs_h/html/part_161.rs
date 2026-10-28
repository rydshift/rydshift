// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WorkerGlobalScope {
    /// `WorkerGlobalScope.ononline`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WorkerGlobalScope.online_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ononline"))]
    pub fn ononline(
        &self,
        feature: crate::web::sys::features::WorkerGlobalScopeOnonline,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `WorkerGlobalScope.ononline`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.WorkerGlobalScope.online_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ononline"))]
    pub fn set_ononline(
        &self,
        feature: crate::web::sys::features::WorkerGlobalScopeOnonline,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `WorkerGlobalScope.onrejectionhandled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onrejectionhandled"))]
    pub fn onrejectionhandled(&self) -> JsValue {
        match self.absent {}
    }

    /// `WorkerGlobalScope.onrejectionhandled`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onrejectionhandled"))]
    pub fn set_onrejectionhandled(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `WorkerGlobalScope.onunhandledrejection`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onunhandledrejection"))]
    pub fn onunhandledrejection(&self) -> JsValue {
        match self.absent {}
    }

    /// `WorkerGlobalScope.onunhandledrejection`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onunhandledrejection"))]
    pub fn set_onunhandledrejection(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `WorkerGlobalScope.origin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "origin"))]
    pub fn origin(&self) -> String {
        match self.absent {}
    }

    /// `WorkerGlobalScope.isSecureContext`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isSecureContext"))]
    pub fn is_secure_context(&self) -> bool {
        match self.absent {}
    }

    /// `WorkerGlobalScope.crossOriginIsolated`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "crossOriginIsolated"))]
    pub fn cross_origin_isolated(&self) -> bool {
        match self.absent {}
    }

    /// `WorkerGlobalScope.reportError`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reportError"))]
    pub fn report_error(&self, e: &JsValue) {
        let _ = e;
        match self.absent {}
    }
}

impl WorkerGlobalScope {
    /// `WorkerGlobalScope.btoa`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "btoa", throws))]
    pub fn btoa(&self, data: &str) -> Result<String, JsError> {
        let _ = data;
        match self.absent {}
    }

    /// `WorkerGlobalScope.atob`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "atob", throws))]
    pub fn atob(&self, data: &str) -> Result<String, InvalidCharacterError> {
        let _ = data;
        match self.absent {}
    }

    /// `WorkerGlobalScope.setTimeout`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setTimeout", throws))]
    pub fn set_timeout(&self, handler: TimerHandler) -> Result<i32, JsError> {
        let _ = handler;
        match self.absent {}
    }

    /// `WorkerGlobalScope.setTimeout`.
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

    /// `WorkerGlobalScope.setTimeout`.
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

    /// `WorkerGlobalScope.clearTimeout`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearTimeout"))]
    pub fn clear_timeout(&self) {
        match self.absent {}
    }

    /// `WorkerGlobalScope.clearTimeout`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearTimeout"))]
    pub fn clear_timeout_with_id(&self, id: i32) {
        let _ = id;
        match self.absent {}
    }

    /// `WorkerGlobalScope.setInterval`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setInterval", throws))]
    pub fn set_interval(&self, handler: TimerHandler) -> Result<i32, JsError> {
        let _ = handler;
        match self.absent {}
    }

    /// `WorkerGlobalScope.setInterval`.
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

    /// `WorkerGlobalScope.setInterval`.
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
}
