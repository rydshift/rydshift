// What `fetch` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `RequestCache`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RequestCache {
    #[cfg_attr(rydshift, rydshift::host(value = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift::host(value = "no-store"))]
    NoStore,
    #[cfg_attr(rydshift, rydshift::host(value = "reload"))]
    Reload,
    #[cfg_attr(rydshift, rydshift::host(value = "no-cache"))]
    NoCache,
    #[cfg_attr(rydshift, rydshift::host(value = "force-cache"))]
    ForceCache,
    #[cfg_attr(rydshift, rydshift::host(value = "only-if-cached"))]
    OnlyIfCached,
}

/// The enumeration `RequestRedirect`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RequestRedirect {
    #[cfg_attr(rydshift, rydshift::host(value = "follow"))]
    Follow,
    #[cfg_attr(rydshift, rydshift::host(value = "error"))]
    Error,
    #[cfg_attr(rydshift, rydshift::host(value = "manual"))]
    Manual,
}

/// The enumeration `RequestDuplex`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RequestDuplex {
    #[cfg_attr(rydshift, rydshift::host(value = "half"))]
    Half,
}

/// The dictionary `ResponseInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ResponseInit {
    #[cfg_attr(rydshift, rydshift::host(member = "status"))]
    pub status: Option<u16>,
    #[cfg_attr(rydshift, rydshift::host(member = "statusText"))]
    pub status_text: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "headers"))]
    pub headers: Option<HeadersInit>,
}

/// The enumeration `ResponseType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ResponseType {
    #[cfg_attr(rydshift, rydshift::host(value = "basic"))]
    Basic,
    #[cfg_attr(rydshift, rydshift::host(value = "cors"))]
    Cors,
    #[cfg_attr(rydshift, rydshift::host(value = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift::host(value = "error"))]
    Error,
    #[cfg_attr(rydshift, rydshift::host(value = "opaque"))]
    Opaque,
    #[cfg_attr(rydshift, rydshift::host(value = "opaqueredirect"))]
    Opaqueredirect,
}

/// The dictionary `DeferredRequestInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct DeferredRequestInit {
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
    #[cfg_attr(rydshift, rydshift::host(member = "activateAfter"))]
    pub activate_after: Option<f64>,
}

/// The enumeration `RequestPriority`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RequestPriority {
    #[cfg_attr(rydshift, rydshift::host(value = "high"))]
    High,
    #[cfg_attr(rydshift, rydshift::host(value = "low"))]
    Low,
    #[cfg_attr(rydshift, rydshift::host(value = "auto"))]
    Auto,
}
