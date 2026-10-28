// What `service-workers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Clients {
    /// `Clients.get`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "get", throws, promise))]
    pub fn get(&self, id: &str) -> Promised<Result<Option<Client>, SecurityError>> {
        let _ = id;
        match self.absent {}
    }

    /// `Clients.matchAll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "matchAll", promise))]
    pub fn match_all(&self) -> Promised<Vec<Client>> {
        match self.absent {}
    }

    /// `Clients.matchAll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "matchAll", promise))]
    pub fn match_all_with_options(&self, options: &ClientQueryOptions) -> Promised<Vec<Client>> {
        let _ = options;
        match self.absent {}
    }

    /// `Clients.openWindow`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "openWindow", throws, promise))]
    pub fn open_window(&self, url: &str) -> Promised<Result<Option<WindowClient>, JsError>> {
        let _ = url;
        match self.absent {}
    }

    /// `Clients.claim`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "claim", throws, promise))]
    pub fn claim(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }
}

/// `ExtendableEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/ExtendableEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ExtendableEvent"))]
pub struct ExtendableEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for ExtendableEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for ExtendableEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ExtendableEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ExtendableEvent {}

impl Handle for ExtendableEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ExtendableEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ExtendableEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ExtendableEvent {
    /// `new ExtendableEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ExtendableEvent", throws))]
    pub fn new(scope: &WorkerGlobalScope, type_: &str) -> Result<ExtendableEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new ExtendableEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ExtendableEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &WorkerGlobalScope,
        type_: &str,
        event_init_dict: &ExtendableEventInit,
    ) -> Result<ExtendableEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }
}

/// `InstallEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/InstallEvent).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.InstallEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "InstallEvent"))]
pub struct InstallEvent {
    pub(in crate::web::sys) parent: ExtendableEvent,
}

impl std::ops::Deref for InstallEvent {
    type Target = ExtendableEvent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &ExtendableEvent {
        &self.parent
    }
}

impl Clone for InstallEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for InstallEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for InstallEvent {}

impl Handle for InstallEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for InstallEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "InstallEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl InstallEvent {
    /// `new InstallEvent(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.InstallEvent.InstallEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "InstallEvent"))]
    pub fn new(
        scope: &WorkerGlobalScope,
        feature: crate::web::sys::features::InstallEvent,
        type_: &str,
    ) -> InstallEvent {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new InstallEvent(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.InstallEvent.InstallEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "InstallEvent"))]
    pub fn new_with_event_init_dict(
        scope: &WorkerGlobalScope,
        feature: crate::web::sys::features::InstallEvent,
        type_: &str,
        event_init_dict: &ExtendableEventInit,
    ) -> InstallEvent {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `InstallEvent.addRoutes`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.InstallEvent.addRoutes`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addRoutes", throws, promise))]
    pub fn add_routes(
        &self,
        feature: crate::web::sys::features::InstallEventAddRoutes,
        rules: RouterRuleOrRouterRuleSequence,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, rules);
        match self.absent {}
    }
}
