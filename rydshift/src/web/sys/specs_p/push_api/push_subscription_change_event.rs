// What `push-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `PushSubscriptionChangeEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/PushSubscriptionChangeEvent).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PushSubscriptionChangeEvent`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "PushSubscriptionChangeEvent")
)]
pub struct PushSubscriptionChangeEvent {
    pub(in crate::web::sys) parent: ExtendableEvent,
}

impl std::ops::Deref for PushSubscriptionChangeEvent {
    type Target = ExtendableEvent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &ExtendableEvent {
        &self.parent
    }
}

impl Clone for PushSubscriptionChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PushSubscriptionChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PushSubscriptionChangeEvent {}

impl Handle for PushSubscriptionChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PushSubscriptionChangeEvent {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "PushSubscriptionChangeEvent")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PushSubscriptionChangeEvent {
    /// `new PushSubscriptionChangeEvent(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PushSubscriptionChangeEvent.PushSubscriptionChangeEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "PushSubscriptionChangeEvent")
    )]
    pub fn new(
        scope: &WorkerGlobalScope,
        feature: crate::web::sys::features::PushSubscriptionChangeEvent,
        type_: &str,
    ) -> PushSubscriptionChangeEvent {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new PushSubscriptionChangeEvent(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PushSubscriptionChangeEvent.PushSubscriptionChangeEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "PushSubscriptionChangeEvent")
    )]
    pub fn new_with_event_init_dict(
        scope: &WorkerGlobalScope,
        feature: crate::web::sys::features::PushSubscriptionChangeEvent,
        type_: &str,
        event_init_dict: &PushSubscriptionChangeEventInit,
    ) -> PushSubscriptionChangeEvent {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `PushSubscriptionChangeEvent.newSubscription`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PushSubscriptionChangeEvent.newSubscription`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "newSubscription"))]
    pub fn new_subscription(&self) -> Option<PushSubscription> {
        match self.absent {}
    }

    /// `PushSubscriptionChangeEvent.oldSubscription`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PushSubscriptionChangeEvent.oldSubscription`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oldSubscription"))]
    pub fn old_subscription(&self) -> Option<PushSubscription> {
        match self.absent {}
    }
}

impl ServiceWorkerRegistration {
    /// `ServiceWorkerRegistration.pushManager`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pushManager", throws))]
    pub fn push_manager(&self) -> Result<PushManager, JsError> {
        match self.absent {}
    }
}

impl ServiceWorkerGlobalScope {
    /// `ServiceWorkerGlobalScope.onpush`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpush"))]
    pub fn onpush(&self) -> JsValue {
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onpush`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpush"))]
    pub fn set_onpush(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onpushsubscriptionchange`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.pushsubscriptionchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpushsubscriptionchange"))]
    pub fn onpushsubscriptionchange(
        &self,
        feature: crate::web::sys::features::ServiceWorkerGlobalScopeOnpushsubscriptionchange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onpushsubscriptionchange`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.pushsubscriptionchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpushsubscriptionchange"))]
    pub fn set_onpushsubscriptionchange(
        &self,
        feature: crate::web::sys::features::ServiceWorkerGlobalScopeOnpushsubscriptionchange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// The dictionary `PushSubscriptionOptionsInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PushSubscriptionOptionsInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "userVisibleOnly"))]
    pub user_visible_only: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "applicationServerKey"))]
    pub application_server_key: Option<Option<BufferSourceOrString>>,
}

/// The enumeration `PushEncryptionKeyName`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PushEncryptionKeyName {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "p256dh"))]
    P256Dh,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "auth"))]
    Auth,
}

/// The dictionary `PushSubscriptionJSON`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PushSubscriptionJson {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "endpoint"))]
    pub endpoint: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "expirationTime"))]
    pub expiration_time: Option<Option<u64>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "keys"))]
    pub keys: Option<PushSubscriptionKeys>,
}

/// The dictionary `PushEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PushEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "data"))]
    pub data: Option<Option<PushMessageDataInit>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "notification"))]
    pub notification: Option<Option<Notification>>,
}
