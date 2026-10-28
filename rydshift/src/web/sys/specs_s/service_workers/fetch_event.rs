// What `service-workers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `FetchEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/FetchEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "FetchEvent"))]
pub struct FetchEvent {
    pub(in crate::web::sys) parent: ExtendableEvent,
}

impl std::ops::Deref for FetchEvent {
    type Target = ExtendableEvent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &ExtendableEvent {
        &self.parent
    }
}

impl Clone for FetchEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FetchEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FetchEvent {}

impl Handle for FetchEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FetchEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "FetchEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl FetchEvent {
    /// `new FetchEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "FetchEvent", throws))]
    pub fn new(
        scope: &WorkerGlobalScope,
        type_: &str,
        event_init_dict: &FetchEventInit,
    ) -> Result<FetchEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `FetchEvent.request`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "request"))]
    pub fn request(&self) -> Request {
        match self.absent {}
    }

    /// `FetchEvent.preloadResponse`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "preloadResponse", throws, promise)
    )]
    pub fn preload_response(&self) -> Promised<Result<JsValue, JsError>> {
        match self.absent {}
    }

    /// `FetchEvent.clientId`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "clientId"))]
    pub fn client_id(&self) -> String {
        match self.absent {}
    }

    /// `FetchEvent.resultingClientId`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "resultingClientId"))]
    pub fn resulting_client_id(&self) -> String {
        match self.absent {}
    }

    /// `FetchEvent.handled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "handled", throws, promise))]
    pub fn handled(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }
}

/// `ExtendableMessageEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/ExtendableMessageEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ExtendableMessageEvent"))]
pub struct ExtendableMessageEvent {
    pub(in crate::web::sys) parent: ExtendableEvent,
}

impl std::ops::Deref for ExtendableMessageEvent {
    type Target = ExtendableEvent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &ExtendableEvent {
        &self.parent
    }
}

impl Clone for ExtendableMessageEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ExtendableMessageEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ExtendableMessageEvent {}

impl Handle for ExtendableMessageEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ExtendableMessageEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ExtendableMessageEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ExtendableMessageEvent {
    /// `new ExtendableMessageEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "ExtendableMessageEvent", throws)
    )]
    pub fn new(scope: &WorkerGlobalScope, type_: &str) -> Result<ExtendableMessageEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new ExtendableMessageEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "ExtendableMessageEvent", throws)
    )]
    pub fn new_with_event_init_dict(
        scope: &WorkerGlobalScope,
        type_: &str,
        event_init_dict: &ExtendableMessageEventInit,
    ) -> Result<ExtendableMessageEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `ExtendableMessageEvent.data`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "data"))]
    pub fn data(&self) -> JsValue {
        match self.absent {}
    }

    /// `ExtendableMessageEvent.origin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "origin"))]
    pub fn origin(&self) -> String {
        match self.absent {}
    }

    /// `ExtendableMessageEvent.lastEventId`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lastEventId"))]
    pub fn last_event_id(&self) -> String {
        match self.absent {}
    }

    /// `ExtendableMessageEvent.source`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "source"))]
    pub fn source(&self) -> Option<ClientOrServiceWorkerOrMessagePort> {
        match self.absent {}
    }

    /// `ExtendableMessageEvent.ports`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ports"))]
    pub fn ports(&self) -> Vec<MessagePort> {
        match self.absent {}
    }
}
