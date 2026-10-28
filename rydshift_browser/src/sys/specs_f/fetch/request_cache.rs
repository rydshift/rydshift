// What `fetch` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `RequestCache`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RequestCache {
    #[cfg_attr(rydshift, rydshift::web(value = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift::web(value = "no-store"))]
    NoStore,
    #[cfg_attr(rydshift, rydshift::web(value = "reload"))]
    Reload,
    #[cfg_attr(rydshift, rydshift::web(value = "no-cache"))]
    NoCache,
    #[cfg_attr(rydshift, rydshift::web(value = "force-cache"))]
    ForceCache,
    #[cfg_attr(rydshift, rydshift::web(value = "only-if-cached"))]
    OnlyIfCached,
}

/// The enumeration `RequestRedirect`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RequestRedirect {
    #[cfg_attr(rydshift, rydshift::web(value = "follow"))]
    Follow,
    #[cfg_attr(rydshift, rydshift::web(value = "error"))]
    Error,
    #[cfg_attr(rydshift, rydshift::web(value = "manual"))]
    Manual,
}

/// The enumeration `RequestDuplex`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RequestDuplex {
    #[cfg_attr(rydshift, rydshift::web(value = "half"))]
    Half,
}

/// The dictionary `ResponseInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct ResponseInit {
    #[cfg_attr(rydshift, rydshift::web(member = "status"))]
    pub status: Option<u16>,
    #[cfg_attr(rydshift, rydshift::web(member = "statusText"))]
    pub status_text: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "headers"))]
    pub headers: Option<HeadersInit>,
}

/// The enumeration `ResponseType`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ResponseType {
    #[cfg_attr(rydshift, rydshift::web(value = "basic"))]
    Basic,
    #[cfg_attr(rydshift, rydshift::web(value = "cors"))]
    Cors,
    #[cfg_attr(rydshift, rydshift::web(value = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift::web(value = "error"))]
    Error,
    #[cfg_attr(rydshift, rydshift::web(value = "opaque"))]
    Opaque,
    #[cfg_attr(rydshift, rydshift::web(value = "opaqueredirect"))]
    Opaqueredirect,
}

/// The dictionary `DeferredRequestInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct DeferredRequestInit {
    #[cfg_attr(rydshift, rydshift::web(member = "method"))]
    pub method: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "headers"))]
    pub headers: Option<HeadersInit>,
    #[cfg_attr(rydshift, rydshift::web(member = "body"))]
    pub body: Option<Option<BodyInit>>,
    #[cfg_attr(rydshift, rydshift::web(member = "referrer"))]
    pub referrer: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "referrerPolicy"))]
    pub referrer_policy: Option<ReferrerPolicy>,
    #[cfg_attr(rydshift, rydshift::web(member = "mode"))]
    pub mode: Option<RequestMode>,
    #[cfg_attr(rydshift, rydshift::web(member = "credentials"))]
    pub credentials: Option<RequestCredentials>,
    #[cfg_attr(rydshift, rydshift::web(member = "cache"))]
    pub cache: Option<RequestCache>,
    #[cfg_attr(rydshift, rydshift::web(member = "redirect"))]
    pub redirect: Option<RequestRedirect>,
    #[cfg_attr(rydshift, rydshift::web(member = "integrity"))]
    pub integrity: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "keepalive"))]
    pub keepalive: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "signal"))]
    pub signal: Option<Option<AbortSignal>>,
    #[cfg_attr(rydshift, rydshift::web(member = "duplex"))]
    pub duplex: Option<RequestDuplex>,
    #[cfg_attr(rydshift, rydshift::web(member = "priority"))]
    pub priority: Option<RequestPriority>,
    #[cfg_attr(rydshift, rydshift::web(member = "window"))]
    pub window: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::web(member = "targetAddressSpace"))]
    pub target_address_space: Option<IpAddressSpace>,
    #[cfg_attr(rydshift, rydshift::web(member = "privateToken"))]
    pub private_token: Option<PrivateToken>,
    #[cfg_attr(rydshift, rydshift::web(member = "activateAfter"))]
    pub activate_after: Option<f64>,
}

/// The enumeration `RequestPriority`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RequestPriority {
    #[cfg_attr(rydshift, rydshift::web(value = "high"))]
    High,
    #[cfg_attr(rydshift, rydshift::web(value = "low"))]
    Low,
    #[cfg_attr(rydshift, rydshift::web(value = "auto"))]
    Auto,
}
