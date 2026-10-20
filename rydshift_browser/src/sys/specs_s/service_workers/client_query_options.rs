// What `service-workers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `ClientQueryOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ClientQueryOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "includeUncontrolled"))]
    pub include_uncontrolled: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: Option<ClientType>,
}

/// The dictionary `ExtendableEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ExtendableEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
}

/// The dictionary `RouterRule`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct RouterRule {
    #[cfg_attr(rydshift, rydshift::host(member = "condition"))]
    pub condition: RouterCondition,
    #[cfg_attr(rydshift, rydshift::host(member = "source"))]
    pub source: RouterSource,
}

/// The dictionary `FetchEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct FetchEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "request"))]
    pub request: Request,
    #[cfg_attr(rydshift, rydshift::host(member = "clientId"))]
    pub client_id: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "resultingClientId"))]
    pub resulting_client_id: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "replacesClientId"))]
    pub replaces_client_id: Option<String>,
}

/// The dictionary `ExtendableMessageEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ExtendableMessageEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "data"))]
    pub data: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "origin"))]
    pub origin: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "lastEventId"))]
    pub last_event_id: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "source"))]
    pub source: Option<Option<ClientOrServiceWorkerOrMessagePort>>,
    #[cfg_attr(rydshift, rydshift::host(member = "ports"))]
    pub ports: Option<Vec<MessagePort>>,
}

/// The dictionary `MultiCacheQueryOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct MultiCacheQueryOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "ignoreSearch"))]
    pub ignore_search: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "ignoreMethod"))]
    pub ignore_method: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "ignoreVary"))]
    pub ignore_vary: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cacheName"))]
    pub cache_name: Option<String>,
}

/// The dictionary `RouterCondition`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RouterCondition {
    #[cfg_attr(rydshift, rydshift::host(member = "urlPattern"))]
    pub url_pattern: Option<UrlPatternCompatible>,
    #[cfg_attr(rydshift, rydshift::host(member = "requestMethod"))]
    pub request_method: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "requestMode"))]
    pub request_mode: Option<RequestMode>,
    #[cfg_attr(rydshift, rydshift::host(member = "requestDestination"))]
    pub request_destination: Option<RequestDestination>,
    #[cfg_attr(rydshift, rydshift::host(member = "runningStatus"))]
    pub running_status: Option<RunningStatus>,
}

/// The dictionary `RouterSourceDict`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct RouterSourceDict {
    #[cfg_attr(rydshift, rydshift::host(member = "cacheName"))]
    pub cache_name: Option<String>,
}

/// The enumeration `RouterSourceEnum`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RouterSourceEnum {
    #[cfg_attr(rydshift, rydshift::host(value = "cache"))]
    Cache,
    #[cfg_attr(rydshift, rydshift::host(value = "fetch-event"))]
    FetchEvent,
    #[cfg_attr(rydshift, rydshift::host(value = "network"))]
    Network,
    #[cfg_attr(rydshift, rydshift::host(value = "race-network-and-fetch-handler"))]
    RaceNetworkAndFetchHandler,
}

/// The enumeration `RunningStatus`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RunningStatus {
    #[cfg_attr(rydshift, rydshift::host(value = "running"))]
    Running,
    #[cfg_attr(rydshift, rydshift::host(value = "not-running"))]
    NotRunning,
}
