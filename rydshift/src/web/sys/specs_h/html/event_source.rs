// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `EventSource`: [MDN](https://developer.mozilla.org/docs/Web/API/EventSource).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "EventSource"))]
pub struct EventSource {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for EventSource {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for EventSource {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for EventSource {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for EventSource {}

impl Handle for EventSource {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for EventSource {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "EventSource"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl EventSource {
    /// `new EventSource(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "EventSource", throws))]
    pub fn new(scope: &Global, url: &str) -> Result<EventSource, JsError> {
        let _ = url;
        match scope.absent {}
    }

    /// `new EventSource(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "EventSource", throws))]
    pub fn new_with_event_source_init_dict(
        scope: &Global,
        url: &str,
        event_source_init_dict: &EventSourceInit,
    ) -> Result<EventSource, JsError> {
        let _ = (url, event_source_init_dict);
        match scope.absent {}
    }

    /// `EventSource.url`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "url"))]
    pub fn url(&self) -> String {
        match self.absent {}
    }

    /// `EventSource.withCredentials`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "withCredentials"))]
    pub fn with_credentials(&self) -> bool {
        match self.absent {}
    }

    /// `EventSource.readyState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "readyState"))]
    pub fn ready_state(&self) -> u16 {
        match self.absent {}
    }

    /// `EventSource.onopen`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onopen"))]
    pub fn onopen(&self) -> JsValue {
        match self.absent {}
    }

    /// `EventSource.onopen`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onopen"))]
    pub fn set_onopen(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `EventSource.onmessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmessage"))]
    pub fn onmessage(&self) -> JsValue {
        match self.absent {}
    }

    /// `EventSource.onmessage`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmessage"))]
    pub fn set_onmessage(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `EventSource.onerror`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onerror"))]
    pub fn onerror(&self) -> JsValue {
        match self.absent {}
    }
}

impl EventSource {
    /// `EventSource.onerror`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onerror"))]
    pub fn set_onerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `EventSource.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close"))]
    pub fn close(&self) {
        match self.absent {}
    }
}

impl EventSource {
    /// `EventSource.CONNECTING`.
    pub const CONNECTING: u16 = 0;

    /// `EventSource.OPEN`.
    pub const OPEN: u16 = 1;

    /// `EventSource.CLOSED`.
    pub const CLOSED: u16 = 2;
}

/// `MessageChannel`: [MDN](https://developer.mozilla.org/docs/Web/API/MessageChannel).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MessageChannel"))]
pub struct MessageChannel {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for MessageChannel {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MessageChannel {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MessageChannel {}

impl Handle for MessageChannel {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MessageChannel {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MessageChannel"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
