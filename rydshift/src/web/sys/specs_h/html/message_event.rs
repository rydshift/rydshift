// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `MessageEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/MessageEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MessageEvent"))]
pub struct MessageEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for MessageEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for MessageEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MessageEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MessageEvent {}

impl Handle for MessageEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MessageEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MessageEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MessageEvent {
    /// `new MessageEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "MessageEvent", throws))]
    pub fn new(scope: &Global, type_: &str) -> Result<MessageEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new MessageEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "MessageEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Global,
        type_: &str,
        event_init_dict: &MessageEventInit,
    ) -> Result<MessageEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `MessageEvent.data`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "data"))]
    pub fn data(&self) -> JsValue {
        match self.absent {}
    }

    /// `MessageEvent.origin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "origin"))]
    pub fn origin(&self) -> String {
        match self.absent {}
    }

    /// `MessageEvent.lastEventId`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lastEventId"))]
    pub fn last_event_id(&self) -> String {
        match self.absent {}
    }

    /// `MessageEvent.ports`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ports"))]
    pub fn ports(&self) -> Vec<MessagePort> {
        match self.absent {}
    }

    /// `MessageEvent.initMessageEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MessageEvent.initMessageEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initMessageEvent"))]
    pub fn init_message_event(&self, type_: &str) {
        let _ = type_;
        match self.absent {}
    }

    /// `MessageEvent.initMessageEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MessageEvent.initMessageEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initMessageEvent"))]
    pub fn init_message_event_with_bubbles(&self, type_: &str, bubbles: bool) {
        let _ = (type_, bubbles);
        match self.absent {}
    }

    /// `MessageEvent.initMessageEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MessageEvent.initMessageEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initMessageEvent"))]
    pub fn init_message_event_with_bubbles_and_cancelable(
        &self,
        type_: &str,
        bubbles: bool,
        cancelable: bool,
    ) {
        let _ = (type_, bubbles, cancelable);
        match self.absent {}
    }

    /// `MessageEvent.initMessageEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MessageEvent.initMessageEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initMessageEvent"))]
    pub fn init_message_event_with_bubbles_and_cancelable_and_data(
        &self,
        type_: &str,
        bubbles: bool,
        cancelable: bool,
        data: &JsValue,
    ) {
        let _ = (type_, bubbles, cancelable, data);
        match self.absent {}
    }
}

impl MessageEvent {
    /// `MessageEvent.initMessageEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MessageEvent.initMessageEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initMessageEvent"))]
    pub fn init_message_event_with_bubbles_and_cancelable_and_data_and_origin(
        &self,
        type_: &str,
        bubbles: bool,
        cancelable: bool,
        data: &JsValue,
        origin: &str,
    ) {
        let _ = (type_, bubbles, cancelable, data, origin);
        match self.absent {}
    }

    /// `MessageEvent.initMessageEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MessageEvent.initMessageEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initMessageEvent"))]
    pub fn init_message_event_with_bubbles_and_cancelable_and_data_and_origin_and_last_event_id(
        &self,
        type_: &str,
        bubbles: bool,
        cancelable: bool,
        data: &JsValue,
        origin: &str,
        last_event_id: &str,
    ) {
        let _ = (type_, bubbles, cancelable, data, origin, last_event_id);
        match self.absent {}
    }
}
