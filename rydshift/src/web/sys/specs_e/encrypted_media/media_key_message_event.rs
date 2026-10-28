// What `encrypted-media` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `MediaKeyMessageEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaKeyMessageEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MediaKeyMessageEvent"))]
pub struct MediaKeyMessageEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for MediaKeyMessageEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for MediaKeyMessageEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaKeyMessageEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaKeyMessageEvent {}

impl Handle for MediaKeyMessageEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaKeyMessageEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MediaKeyMessageEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaKeyMessageEvent {
    /// `new MediaKeyMessageEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "MediaKeyMessageEvent", throws)
    )]
    pub fn new(
        scope: &Window,
        type_: &str,
        event_init_dict: &MediaKeyMessageEventInit,
    ) -> Result<MediaKeyMessageEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `MediaKeyMessageEvent.messageType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "messageType"))]
    pub fn message_type(&self) -> MediaKeyMessageType {
        match self.absent {}
    }

    /// `MediaKeyMessageEvent.message`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "message", throws))]
    pub fn message(&self) -> Result<Vec<u8>, JsError> {
        match self.absent {}
    }
}

/// `MediaEncryptedEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaEncryptedEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MediaEncryptedEvent"))]
pub struct MediaEncryptedEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for MediaEncryptedEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for MediaEncryptedEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaEncryptedEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaEncryptedEvent {}

impl Handle for MediaEncryptedEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaEncryptedEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MediaEncryptedEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaEncryptedEvent {
    /// `new MediaEncryptedEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "MediaEncryptedEvent", throws)
    )]
    pub fn new(scope: &Window, type_: &str) -> Result<MediaEncryptedEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new MediaEncryptedEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "MediaEncryptedEvent", throws)
    )]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &MediaEncryptedEventInit,
    ) -> Result<MediaEncryptedEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `MediaEncryptedEvent.initDataType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "initDataType"))]
    pub fn init_data_type(&self) -> String {
        match self.absent {}
    }

    /// `MediaEncryptedEvent.initData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "initData", throws))]
    pub fn init_data(&self) -> Result<Option<Vec<u8>>, JsError> {
        match self.absent {}
    }
}
