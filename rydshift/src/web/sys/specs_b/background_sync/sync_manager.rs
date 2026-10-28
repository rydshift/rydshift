// What `background-sync` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SyncManager`: [MDN](https://developer.mozilla.org/docs/Web/API/SyncManager).
/// Shipped by Blink, not by every engine (browser-compat-data `api.SyncManager`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SyncManager"))]
pub struct SyncManager {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SyncManager {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SyncManager {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SyncManager {}

impl Handle for SyncManager {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SyncManager {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SyncManager"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SyncManager {
    /// `SyncManager.register`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SyncManager.register`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "register", throws, promise))]
    pub fn register(&self, tag: &str) -> Promised<Result<(), JsError>> {
        let _ = tag;
        match self.absent {}
    }

    /// `SyncManager.getTags`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SyncManager.getTags`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getTags", promise))]
    pub fn get_tags(&self) -> Promised<Vec<String>> {
        match self.absent {}
    }
}

/// `SyncEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/SyncEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.SyncEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SyncEvent"))]
pub struct SyncEvent {
    pub(in crate::web::sys) parent: ExtendableEvent,
}

impl std::ops::Deref for SyncEvent {
    type Target = ExtendableEvent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &ExtendableEvent {
        &self.parent
    }
}

impl Clone for SyncEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SyncEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SyncEvent {}

impl Handle for SyncEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SyncEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SyncEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SyncEvent {
    /// `new SyncEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SyncEvent.SyncEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "SyncEvent"))]
    pub fn new(
        scope: &WorkerGlobalScope,
        feature: crate::web::sys::features::SyncEvent,
        type_: &str,
        init: &SyncEventInit,
    ) -> SyncEvent {
        let _ = (feature, type_, init);
        match scope.absent {}
    }

    /// `SyncEvent.tag`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SyncEvent.tag`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "tag"))]
    pub fn tag(&self) -> String {
        match self.absent {}
    }

    /// `SyncEvent.lastChance`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SyncEvent.lastChance`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lastChance"))]
    pub fn last_chance(&self) -> bool {
        match self.absent {}
    }
}

impl ServiceWorkerRegistration {
    /// `ServiceWorkerRegistration.sync`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.sync`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sync"))]
    pub fn sync(
        &self,
        feature: crate::web::sys::features::ServiceWorkerRegistrationSync,
    ) -> SyncManager {
        let _ = feature;
        match self.absent {}
    }
}

impl ServiceWorkerGlobalScope {
    /// `ServiceWorkerGlobalScope.onsync`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.sync_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onsync"))]
    pub fn onsync(
        &self,
        feature: crate::web::sys::features::ServiceWorkerGlobalScopeOnsync,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onsync`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.sync_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onsync"))]
    pub fn set_onsync(
        &self,
        feature: crate::web::sys::features::ServiceWorkerGlobalScopeOnsync,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// The dictionary `SyncEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct SyncEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "tag"))]
    pub tag: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "lastChance"))]
    pub last_chance: Option<bool>,
}
