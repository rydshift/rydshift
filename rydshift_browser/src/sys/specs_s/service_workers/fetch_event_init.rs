// What `service-workers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `FetchEventInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct FetchEventInit {
    #[cfg_attr(rydshift, rydshift::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "request"))]
    pub request: Request,
    #[cfg_attr(rydshift, rydshift::web(member = "clientId"))]
    pub client_id: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "resultingClientId"))]
    pub resulting_client_id: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "replacesClientId"))]
    pub replaces_client_id: Option<String>,
}

/// The dictionary `ExtendableMessageEventInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct ExtendableMessageEventInit {
    #[cfg_attr(rydshift, rydshift::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "data"))]
    pub data: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::web(member = "origin"))]
    pub origin: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "lastEventId"))]
    pub last_event_id: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "source"))]
    pub source: Option<Option<ClientOrServiceWorkerOrMessagePort>>,
    #[cfg_attr(rydshift, rydshift::web(member = "ports"))]
    pub ports: Option<Vec<MessagePort>>,
}

/// The dictionary `MultiCacheQueryOptions`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct MultiCacheQueryOptions {
    #[cfg_attr(rydshift, rydshift::web(member = "ignoreSearch"))]
    pub ignore_search: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "ignoreMethod"))]
    pub ignore_method: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "ignoreVary"))]
    pub ignore_vary: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "cacheName"))]
    pub cache_name: Option<String>,
}

/// The dictionary `RouterCondition`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct RouterCondition {
    #[cfg_attr(rydshift, rydshift::web(member = "urlPattern"))]
    pub url_pattern: Option<UrlPatternCompatible>,
    #[cfg_attr(rydshift, rydshift::web(member = "requestMethod"))]
    pub request_method: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "requestMode"))]
    pub request_mode: Option<RequestMode>,
    #[cfg_attr(rydshift, rydshift::web(member = "requestDestination"))]
    pub request_destination: Option<RequestDestination>,
    #[cfg_attr(rydshift, rydshift::web(member = "runningStatus"))]
    pub running_status: Option<RunningStatus>,
}

/// The dictionary `RouterSourceDict`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct RouterSourceDict {
    #[cfg_attr(rydshift, rydshift::web(member = "cacheName"))]
    pub cache_name: Option<String>,
}

/// The enumeration `RouterSourceEnum`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RouterSourceEnum {
    #[cfg_attr(rydshift, rydshift::web(value = "cache"))]
    Cache,
    #[cfg_attr(rydshift, rydshift::web(value = "fetch-event"))]
    FetchEvent,
    #[cfg_attr(rydshift, rydshift::web(value = "network"))]
    Network,
    #[cfg_attr(rydshift, rydshift::web(value = "race-network-and-fetch-handler"))]
    RaceNetworkAndFetchHandler,
}

/// The enumeration `RunningStatus`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RunningStatus {
    #[cfg_attr(rydshift, rydshift::web(value = "running"))]
    Running,
    #[cfg_attr(rydshift, rydshift::web(value = "not-running"))]
    NotRunning,
}
