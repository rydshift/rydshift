// What `fetch` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Request {
    /// `new Request(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Request", throws))]
    pub fn new(scope: &Global, input: RequestInfo) -> Result<Request, JsError> {
        let _ = input;
        match scope.absent {}
    }

    /// `new Request(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Request", throws))]
    pub fn new_with_init(
        scope: &Global,
        input: RequestInfo,
        init: &RequestInit,
    ) -> Result<Request, JsError> {
        let _ = (input, init);
        match scope.absent {}
    }

    /// `Request.method`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "method"))]
    pub fn method(&self) -> String {
        match self.absent {}
    }

    /// `Request.url`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "url"))]
    pub fn url(&self) -> String {
        match self.absent {}
    }

    /// `Request.headers`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "headers"))]
    pub fn headers(&self) -> Headers {
        match self.absent {}
    }

    /// `Request.destination`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "destination"))]
    pub fn destination(&self) -> RequestDestination {
        match self.absent {}
    }

    /// `Request.referrer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "referrer"))]
    pub fn referrer(&self) -> String {
        match self.absent {}
    }

    /// `Request.referrerPolicy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "referrerPolicy"))]
    pub fn referrer_policy(&self) -> ReferrerPolicy {
        match self.absent {}
    }

    /// `Request.mode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "mode"))]
    pub fn mode(&self) -> RequestMode {
        match self.absent {}
    }

    /// `Request.credentials`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "credentials"))]
    pub fn credentials(&self) -> RequestCredentials {
        match self.absent {}
    }
}

impl Request {
    /// `Request.cache`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cache"))]
    pub fn cache(&self) -> RequestCache {
        match self.absent {}
    }

    /// `Request.redirect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "redirect"))]
    pub fn redirect(&self) -> RequestRedirect {
        match self.absent {}
    }

    /// `Request.integrity`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "integrity"))]
    pub fn integrity(&self) -> String {
        match self.absent {}
    }

    /// `Request.keepalive`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Request.keepalive`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "keepalive"))]
    pub fn keepalive(&self, feature: crate::web::sys::features::RequestKeepalive) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `Request.isReloadNavigation`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Request.isReloadNavigation`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isReloadNavigation"))]
    pub fn is_reload_navigation(
        &self,
        feature: crate::web::sys::features::RequestIsReloadNavigation,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `Request.isHistoryNavigation`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Request.isHistoryNavigation`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isHistoryNavigation"))]
    pub fn is_history_navigation(
        &self,
        feature: crate::web::sys::features::RequestIsHistoryNavigation,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `Request.signal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "signal"))]
    pub fn signal(&self) -> AbortSignal {
        match self.absent {}
    }

    /// `Request.duplex`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Request.duplex`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "duplex"))]
    pub fn duplex(&self, feature: crate::web::sys::features::RequestDuplex) -> RequestDuplex {
        let _ = feature;
        match self.absent {}
    }

    /// `Request.clone`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clone", throws))]
    pub fn clone_request(&self) -> Result<Request, JsError> {
        match self.absent {}
    }

    /// `Request.body`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Request.body`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "body"))]
    pub fn body(&self, feature: crate::web::sys::features::RequestBody) -> Option<ReadableStream> {
        let _ = feature;
        match self.absent {}
    }
}
