// What `periodic-background-sync` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `PeriodicSyncManager`: [MDN](https://developer.mozilla.org/docs/Web/API/PeriodicSyncManager).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PeriodicSyncManager`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PeriodicSyncManager"))]
pub struct PeriodicSyncManager {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for PeriodicSyncManager {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PeriodicSyncManager {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PeriodicSyncManager {}

impl Handle for PeriodicSyncManager {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PeriodicSyncManager {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PeriodicSyncManager"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PeriodicSyncManager {
    /// `PeriodicSyncManager.register`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PeriodicSyncManager.register`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "register", throws, promise))]
    pub fn register(&self, tag: &str) -> Promised<Result<(), JsError>> {
        let _ = tag;
        match self.absent {}
    }

    /// `PeriodicSyncManager.register`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PeriodicSyncManager.register`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "register", throws, promise))]
    pub fn register_with_options(
        &self,
        tag: &str,
        options: &BackgroundSyncOptions,
    ) -> Promised<Result<(), JsError>> {
        let _ = (tag, options);
        match self.absent {}
    }

    /// `PeriodicSyncManager.getTags`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PeriodicSyncManager.getTags`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getTags", promise))]
    pub fn get_tags(&self) -> Promised<Vec<String>> {
        match self.absent {}
    }

    /// `PeriodicSyncManager.unregister`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PeriodicSyncManager.unregister`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "unregister", promise))]
    pub fn unregister(&self, tag: &str) -> Promised<()> {
        let _ = tag;
        match self.absent {}
    }
}

/// `PeriodicSyncEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/PeriodicSyncEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PeriodicSyncEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PeriodicSyncEvent"))]
pub struct PeriodicSyncEvent {
    pub(in crate::web::sys) parent: ExtendableEvent,
}

impl std::ops::Deref for PeriodicSyncEvent {
    type Target = ExtendableEvent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &ExtendableEvent {
        &self.parent
    }
}

impl Clone for PeriodicSyncEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PeriodicSyncEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PeriodicSyncEvent {}

impl Handle for PeriodicSyncEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PeriodicSyncEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PeriodicSyncEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PeriodicSyncEvent {
    /// `new PeriodicSyncEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PeriodicSyncEvent.PeriodicSyncEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "PeriodicSyncEvent"))]
    pub fn new(
        scope: &WorkerGlobalScope,
        feature: crate::web::sys::features::PeriodicSyncEvent,
        type_: &str,
        init: &PeriodicSyncEventInit,
    ) -> PeriodicSyncEvent {
        let _ = (feature, type_, init);
        match scope.absent {}
    }

    /// `PeriodicSyncEvent.tag`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PeriodicSyncEvent.tag`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "tag"))]
    pub fn tag(&self) -> String {
        match self.absent {}
    }
}

impl ServiceWorkerRegistration {
    /// `ServiceWorkerRegistration.periodicSync`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.periodicSync`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "periodicSync"))]
    pub fn periodic_sync(
        &self,
        feature: crate::web::sys::features::ServiceWorkerRegistrationPeriodicSync,
    ) -> PeriodicSyncManager {
        let _ = feature;
        match self.absent {}
    }
}

impl ServiceWorkerGlobalScope {
    /// `ServiceWorkerGlobalScope.onperiodicsync`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.periodicsync_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onperiodicsync"))]
    pub fn onperiodicsync(
        &self,
        feature: crate::web::sys::features::ServiceWorkerGlobalScopeOnperiodicsync,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onperiodicsync`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.periodicsync_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onperiodicsync"))]
    pub fn set_onperiodicsync(
        &self,
        feature: crate::web::sys::features::ServiceWorkerGlobalScopeOnperiodicsync,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// The dictionary `BackgroundSyncOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct BackgroundSyncOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "minInterval"))]
    pub min_interval: Option<u64>,
}
