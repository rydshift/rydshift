// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ServiceWorker {
    /// `ServiceWorker.onerror`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onerror"))]
    pub fn onerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `ServiceWorker.onerror`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onerror"))]
    pub fn set_onerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// The global object of the scope the program runs in: a window's, or a worker's.
/// What every global scope has: `WindowOrWorkerGlobalScope`.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Global"))]
pub struct Global {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Global {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Global {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Global {}

impl Handle for Global {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Global {
    /// `Global.origin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "origin"))]
    pub fn origin(&self) -> String {
        match self.absent {}
    }

    /// `Global.isSecureContext`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isSecureContext"))]
    pub fn is_secure_context(&self) -> bool {
        match self.absent {}
    }

    /// `Global.crossOriginIsolated`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "crossOriginIsolated"))]
    pub fn cross_origin_isolated(&self) -> bool {
        match self.absent {}
    }

    /// `Global.reportError`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reportError"))]
    pub fn report_error(&self, e: &JsValue) {
        let _ = e;
        match self.absent {}
    }

    /// `Global.btoa`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "btoa", throws))]
    pub fn btoa(&self, data: &str) -> Result<String, JsError> {
        let _ = data;
        match self.absent {}
    }

    /// `Global.atob`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "atob", throws))]
    pub fn atob(&self, data: &str) -> Result<String, InvalidCharacterError> {
        let _ = data;
        match self.absent {}
    }

    /// `Global.setTimeout`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setTimeout", throws))]
    pub fn set_timeout(&self, handler: TimerHandler) -> Result<i32, JsError> {
        let _ = handler;
        match self.absent {}
    }

    /// `Global.setTimeout`.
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

    /// `Global.setTimeout`.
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

    /// `Global.clearTimeout`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearTimeout"))]
    pub fn clear_timeout(&self) {
        match self.absent {}
    }
}
