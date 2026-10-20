// What `fetch` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.fetchLater`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.fetchLater`).
    #[cfg_attr(rydshift, rydshift::host(method = "fetchLater", throws))]
    pub fn fetch_later(
        &self,
        feature: crate::features::WindowFetchLater,
        input: RequestInfo,
    ) -> Result<FetchLaterResult, JsError> {
        let _ = (feature, input);
        match self.absent {}
    }

    /// `Window.fetchLater`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.fetchLater`).
    #[cfg_attr(rydshift, rydshift::host(method = "fetchLater", throws))]
    pub fn fetch_later_with_init(
        &self,
        feature: crate::features::WindowFetchLater,
        input: RequestInfo,
        init: &DeferredRequestInit,
    ) -> Result<FetchLaterResult, JsError> {
        let _ = (feature, input, init);
        match self.absent {}
    }

    /// `Window.fetch`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "fetch", throws, promise))]
    pub fn fetch(&self, input: RequestInfo) -> Promised<Result<Response, JsError>> {
        let _ = input;
        match self.absent {}
    }

    /// `Window.fetch`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "fetch", throws, promise))]
    pub fn fetch_with_init(
        &self,
        input: RequestInfo,
        init: &RequestInit,
    ) -> Promised<Result<Response, JsError>> {
        let _ = (input, init);
        match self.absent {}
    }
}

impl WorkerGlobalScope {
    /// `WorkerGlobalScope.fetch`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "fetch", throws, promise))]
    pub fn fetch(&self, input: RequestInfo) -> Promised<Result<Response, JsError>> {
        let _ = input;
        match self.absent {}
    }

    /// `WorkerGlobalScope.fetch`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "fetch", throws, promise))]
    pub fn fetch_with_init(
        &self,
        input: RequestInfo,
        init: &RequestInit,
    ) -> Promised<Result<Response, JsError>> {
        let _ = (input, init);
        match self.absent {}
    }
}

impl Global {
    /// `Global.fetch`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "fetch", throws, promise))]
    pub fn fetch(&self, input: RequestInfo) -> Promised<Result<Response, JsError>> {
        let _ = input;
        match self.absent {}
    }

    /// `Global.fetch`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "fetch", throws, promise))]
    pub fn fetch_with_init(
        &self,
        input: RequestInfo,
        init: &RequestInit,
    ) -> Promised<Result<Response, JsError>> {
        let _ = (input, init);
        match self.absent {}
    }
}

/// The dictionary `RequestInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RequestInit {
    #[cfg_attr(rydshift, rydshift::host(member = "method"))]
    pub method: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "headers"))]
    pub headers: Option<HeadersInit>,
    #[cfg_attr(rydshift, rydshift::host(member = "body"))]
    pub body: Option<Option<BodyInit>>,
    #[cfg_attr(rydshift, rydshift::host(member = "referrer"))]
    pub referrer: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "referrerPolicy"))]
    pub referrer_policy: Option<ReferrerPolicy>,
    #[cfg_attr(rydshift, rydshift::host(member = "mode"))]
    pub mode: Option<RequestMode>,
    #[cfg_attr(rydshift, rydshift::host(member = "credentials"))]
    pub credentials: Option<RequestCredentials>,
    #[cfg_attr(rydshift, rydshift::host(member = "cache"))]
    pub cache: Option<RequestCache>,
    #[cfg_attr(rydshift, rydshift::host(member = "redirect"))]
    pub redirect: Option<RequestRedirect>,
    #[cfg_attr(rydshift, rydshift::host(member = "integrity"))]
    pub integrity: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "keepalive"))]
    pub keepalive: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "signal"))]
    pub signal: Option<Option<AbortSignal>>,
    #[cfg_attr(rydshift, rydshift::host(member = "duplex"))]
    pub duplex: Option<RequestDuplex>,
    #[cfg_attr(rydshift, rydshift::host(member = "priority"))]
    pub priority: Option<RequestPriority>,
    #[cfg_attr(rydshift, rydshift::host(member = "window"))]
    pub window: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "targetAddressSpace"))]
    pub target_address_space: Option<IpAddressSpace>,
    #[cfg_attr(rydshift, rydshift::host(member = "privateToken"))]
    pub private_token: Option<PrivateToken>,
}

/// The enumeration `RequestDestination`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RequestDestination {
    #[cfg_attr(rydshift, rydshift::host(value = ""))]
    Empty,
    #[cfg_attr(rydshift, rydshift::host(value = "audio"))]
    Audio,
    #[cfg_attr(rydshift, rydshift::host(value = "audioworklet"))]
    Audioworklet,
    #[cfg_attr(rydshift, rydshift::host(value = "document"))]
    Document,
    #[cfg_attr(rydshift, rydshift::host(value = "embed"))]
    Embed,
    #[cfg_attr(rydshift, rydshift::host(value = "font"))]
    Font,
    #[cfg_attr(rydshift, rydshift::host(value = "frame"))]
    Frame,
    #[cfg_attr(rydshift, rydshift::host(value = "iframe"))]
    Iframe,
    #[cfg_attr(rydshift, rydshift::host(value = "image"))]
    Image,
    #[cfg_attr(rydshift, rydshift::host(value = "json"))]
    Json,
    #[cfg_attr(rydshift, rydshift::host(value = "manifest"))]
    Manifest,
    #[cfg_attr(rydshift, rydshift::host(value = "object"))]
    Object,
    #[cfg_attr(rydshift, rydshift::host(value = "paintworklet"))]
    Paintworklet,
    #[cfg_attr(rydshift, rydshift::host(value = "report"))]
    Report,
    #[cfg_attr(rydshift, rydshift::host(value = "script"))]
    Script,
    #[cfg_attr(rydshift, rydshift::host(value = "sharedworker"))]
    Sharedworker,
    #[cfg_attr(rydshift, rydshift::host(value = "style"))]
    Style,
    #[cfg_attr(rydshift, rydshift::host(value = "text"))]
    Text,
    #[cfg_attr(rydshift, rydshift::host(value = "track"))]
    Track,
    #[cfg_attr(rydshift, rydshift::host(value = "video"))]
    Video,
    #[cfg_attr(rydshift, rydshift::host(value = "worker"))]
    Worker,
    #[cfg_attr(rydshift, rydshift::host(value = "xslt"))]
    Xslt,
}

/// The enumeration `RequestMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RequestMode {
    #[cfg_attr(rydshift, rydshift::host(value = "navigate"))]
    Navigate,
    #[cfg_attr(rydshift, rydshift::host(value = "same-origin"))]
    SameOrigin,
    #[cfg_attr(rydshift, rydshift::host(value = "no-cors"))]
    NoCors,
    #[cfg_attr(rydshift, rydshift::host(value = "cors"))]
    Cors,
}

/// The enumeration `RequestCredentials`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RequestCredentials {
    #[cfg_attr(rydshift, rydshift::host(value = "omit"))]
    Omit,
    #[cfg_attr(rydshift, rydshift::host(value = "same-origin"))]
    SameOrigin,
    #[cfg_attr(rydshift, rydshift::host(value = "include"))]
    Include,
}
