// What `push-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PushSubscription {
    /// `PushSubscription.endpoint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "endpoint"))]
    pub fn endpoint(&self) -> String {
        match self.absent {}
    }

    /// `PushSubscription.expirationTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "expirationTime"))]
    pub fn expiration_time(&self) -> Option<u64> {
        match self.absent {}
    }

    /// `PushSubscription.options`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "options"))]
    pub fn options(&self) -> PushSubscriptionOptions {
        match self.absent {}
    }

    /// `PushSubscription.getKey`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getKey"))]
    pub fn get_key(&self, name: PushEncryptionKeyName) -> Option<Vec<u8>> {
        let _ = name;
        match self.absent {}
    }

    /// `PushSubscription.unsubscribe`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "unsubscribe", throws, promise))]
    pub fn unsubscribe(&self) -> Promised<Result<bool, JsError>> {
        match self.absent {}
    }

    /// `PushSubscription.toJSON`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self) -> PushSubscriptionJson {
        match self.absent {}
    }
}

/// `PushMessageData`: [MDN](https://developer.mozilla.org/docs/Web/API/PushMessageData).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PushMessageData"))]
pub struct PushMessageData {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for PushMessageData {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PushMessageData {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PushMessageData {}

impl Handle for PushMessageData {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PushMessageData {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PushMessageData"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PushMessageData {
    /// `PushMessageData.arrayBuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "arrayBuffer", throws))]
    pub fn array_buffer(&self) -> Result<Vec<u8>, JsError> {
        match self.absent {}
    }

    /// `PushMessageData.blob`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "blob", throws))]
    pub fn blob(&self) -> Result<Blob, JsError> {
        match self.absent {}
    }

    /// `PushMessageData.bytes`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PushMessageData.bytes`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bytes"))]
    pub fn bytes(&self, feature: crate::web::sys::features::PushMessageDataBytes) -> Vec<u8> {
        let _ = feature;
        match self.absent {}
    }

    /// `PushMessageData.json`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "json", throws))]
    pub fn json(&self) -> Result<JsValue, JsError> {
        match self.absent {}
    }

    /// `PushMessageData.text`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "text"))]
    pub fn text(&self) -> String {
        match self.absent {}
    }
}

/// `PushEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/PushEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PushEvent"))]
pub struct PushEvent {
    pub(in crate::web::sys) parent: ExtendableEvent,
}

impl std::ops::Deref for PushEvent {
    type Target = ExtendableEvent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &ExtendableEvent {
        &self.parent
    }
}

impl Clone for PushEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PushEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PushEvent {}

impl Handle for PushEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PushEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PushEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PushEvent {
    /// `new PushEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "PushEvent"))]
    pub fn new(scope: &WorkerGlobalScope, type_: &str) -> PushEvent {
        let _ = type_;
        match scope.absent {}
    }

    /// `new PushEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "PushEvent"))]
    pub fn new_with_event_init_dict(
        scope: &WorkerGlobalScope,
        type_: &str,
        event_init_dict: &PushEventInit,
    ) -> PushEvent {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `PushEvent.data`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "data"))]
    pub fn data(&self) -> Option<PushMessageData> {
        match self.absent {}
    }

    /// `PushEvent.notification`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.PushEvent.notification`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "notification"))]
    pub fn notification(
        &self,
        feature: crate::web::sys::features::PushEventNotification,
    ) -> Option<EventTarget> {
        let _ = feature;
        match self.absent {}
    }
}
