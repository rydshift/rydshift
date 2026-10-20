// What `background-fetch` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl BackgroundFetchRecord {
    /// `BackgroundFetchRecord.request`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRecord.request`).
    #[cfg_attr(rydshift, rydshift::host(getter = "request"))]
    pub fn request(&self) -> Request {
        match self.absent {}
    }

    /// `BackgroundFetchRecord.responseReady`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchRecord.responseReady`).
    #[cfg_attr(rydshift, rydshift::host(getter = "responseReady", throws, promise))]
    pub fn response_ready(&self) -> Promised<Result<Response, JsError>> {
        match self.absent {}
    }
}

/// `BackgroundFetchEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/BackgroundFetchEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchEvent`).
#[cfg_attr(rydshift, rydshift::host(interface = "BackgroundFetchEvent"))]
pub struct BackgroundFetchEvent {
    pub(in crate::sys) parent: ExtendableEvent,
}

impl std::ops::Deref for BackgroundFetchEvent {
    type Target = ExtendableEvent;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &ExtendableEvent {
        &self.parent
    }
}

impl Clone for BackgroundFetchEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BackgroundFetchEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BackgroundFetchEvent {}

impl Handle for BackgroundFetchEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BackgroundFetchEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "BackgroundFetchEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl BackgroundFetchEvent {
    /// `new BackgroundFetchEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchEvent.BackgroundFetchEvent`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "BackgroundFetchEvent"))]
    pub fn new(
        scope: &WorkerGlobalScope,
        feature: crate::features::BackgroundFetchEvent,
        type_: &str,
        init: &BackgroundFetchEventInit,
    ) -> BackgroundFetchEvent {
        let _ = (feature, type_, init);
        match scope.absent {}
    }

    /// `BackgroundFetchEvent.registration`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchEvent.registration`).
    #[cfg_attr(rydshift, rydshift::host(getter = "registration"))]
    pub fn registration(&self) -> BackgroundFetchRegistration {
        match self.absent {}
    }
}

/// `BackgroundFetchUpdateUIEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/BackgroundFetchUpdateUIEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchUpdateUIEvent`).
#[cfg_attr(rydshift, rydshift::host(interface = "BackgroundFetchUpdateUIEvent"))]
pub struct BackgroundFetchUpdateUiEvent {
    pub(in crate::sys) parent: BackgroundFetchEvent,
}

impl std::ops::Deref for BackgroundFetchUpdateUiEvent {
    type Target = BackgroundFetchEvent;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &BackgroundFetchEvent {
        &self.parent
    }
}

impl Clone for BackgroundFetchUpdateUiEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BackgroundFetchUpdateUiEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BackgroundFetchUpdateUiEvent {}

impl Handle for BackgroundFetchUpdateUiEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BackgroundFetchUpdateUiEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "BackgroundFetchUpdateUIEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl BackgroundFetchUpdateUiEvent {
    /// `new BackgroundFetchUpdateUIEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchUpdateUIEvent.BackgroundFetchUpdateUIEvent`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "BackgroundFetchUpdateUIEvent"))]
    pub fn new(
        scope: &WorkerGlobalScope,
        feature: crate::features::BackgroundFetchUpdateUiEvent,
        type_: &str,
        init: &BackgroundFetchEventInit,
    ) -> BackgroundFetchUpdateUiEvent {
        let _ = (feature, type_, init);
        match scope.absent {}
    }

    /// `BackgroundFetchUpdateUIEvent.updateUI`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchUpdateUIEvent.updateUI`).
    #[cfg_attr(rydshift, rydshift::host(method = "updateUI", throws, promise))]
    pub fn update_ui(&self) -> Promised<Result<(), InvalidStateError>> {
        match self.absent {}
    }

    /// `BackgroundFetchUpdateUIEvent.updateUI`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchUpdateUIEvent.updateUI`).
    #[cfg_attr(rydshift, rydshift::host(method = "updateUI", throws, promise))]
    pub fn update_ui_with_options(
        &self,
        options: &BackgroundFetchUiOptions,
    ) -> Promised<Result<(), InvalidStateError>> {
        let _ = options;
        match self.absent {}
    }
}

impl ServiceWorkerRegistration {
    /// `ServiceWorkerRegistration.backgroundFetch`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.backgroundFetch`).
    #[cfg_attr(rydshift, rydshift::host(getter = "backgroundFetch"))]
    pub fn background_fetch(
        &self,
        feature: crate::features::ServiceWorkerRegistrationBackgroundFetch,
    ) -> BackgroundFetchManager {
        let _ = feature;
        match self.absent {}
    }
}
