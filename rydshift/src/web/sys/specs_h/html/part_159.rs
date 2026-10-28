// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MessageChannel {
    /// `new MessageChannel(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "MessageChannel", throws))]
    pub fn new(scope: &Global) -> Result<MessageChannel, JsError> {
        match scope.absent {}
    }

    /// `MessageChannel.port1`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "port1"))]
    pub fn port_1(&self) -> MessagePort {
        match self.absent {}
    }

    /// `MessageChannel.port2`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "port2"))]
    pub fn port_2(&self) -> MessagePort {
        match self.absent {}
    }
}

/// `MessagePort`: [MDN](https://developer.mozilla.org/docs/Web/API/MessagePort).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MessagePort"))]
pub struct MessagePort {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for MessagePort {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for MessagePort {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MessagePort {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MessagePort {}

impl Handle for MessagePort {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MessagePort {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MessagePort"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MessagePort {
    /// `MessagePort.postMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "postMessage", throws))]
    pub fn post_message_with_any_and_object_sequence(
        &self,
        message: &JsValue,
        transfer: &[JsValue],
    ) -> Result<(), DataCloneError> {
        let _ = (message, transfer);
        match self.absent {}
    }

    /// `MessagePort.postMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "postMessage", throws))]
    pub fn post_message_with_any(&self, message: &JsValue) -> Result<(), DataCloneError> {
        let _ = message;
        match self.absent {}
    }

    /// `MessagePort.postMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "postMessage", throws))]
    pub fn post_message_with_any_and_structured_serialize_options(
        &self,
        message: &JsValue,
        options: &StructuredSerializeOptions,
    ) -> Result<(), DataCloneError> {
        let _ = (message, options);
        match self.absent {}
    }

    /// `MessagePort.start`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "start"))]
    pub fn start(&self) {
        match self.absent {}
    }

    /// `MessagePort.close`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close"))]
    pub fn close(&self) {
        match self.absent {}
    }

    /// `MessagePort.onmessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmessage"))]
    pub fn onmessage(&self) -> JsValue {
        match self.absent {}
    }

    /// `MessagePort.onmessage`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmessage"))]
    pub fn set_onmessage(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MessagePort.onmessageerror`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmessageerror"))]
    pub fn onmessageerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `MessagePort.onmessageerror`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmessageerror"))]
    pub fn set_onmessageerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `BroadcastChannel`: [MDN](https://developer.mozilla.org/docs/Web/API/BroadcastChannel).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "BroadcastChannel"))]
pub struct BroadcastChannel {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for BroadcastChannel {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for BroadcastChannel {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BroadcastChannel {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BroadcastChannel {}

impl Handle for BroadcastChannel {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BroadcastChannel {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "BroadcastChannel"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
