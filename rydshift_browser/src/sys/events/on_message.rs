// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `message` events.
pub trait OnMessage {
    /// The interface of the `message` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `message` event, until the listener is dropped.
    fn on_message(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnMessage for BroadcastChannel {
    type Event = MessageEvent;

    fn on_message(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "message", callback)
    }
}

impl OnMessage for DedicatedWorkerGlobalScope {
    type Event = MessageEvent;

    fn on_message(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "message", callback)
    }
}

impl OnMessage for EventSource {
    type Event = MessageEvent;

    fn on_message(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "message", callback)
    }
}

impl OnMessage for MediaKeySession {
    type Event = MediaKeyMessageEvent;

    fn on_message(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "message", callback)
    }
}

impl OnMessage for MessagePort {
    type Event = MessageEvent;

    fn on_message(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "message", callback)
    }
}

impl OnMessage for PresentationConnection {
    type Event = MessageEvent;

    fn on_message(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "message", callback)
    }
}

impl OnMessage for RtcDataChannel {
    type Event = MessageEvent;

    fn on_message(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "message", callback)
    }
}

impl OnMessage for ServiceWorkerContainer {
    type Event = MessageEvent;

    fn on_message(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "message", callback)
    }
}

impl OnMessage for ServiceWorkerGlobalScope {
    type Event = ExtendableMessageEvent;

    fn on_message(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "message", callback)
    }
}

impl OnMessage for WebSocket {
    type Event = MessageEvent;

    fn on_message(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "message", callback)
    }
}

impl OnMessage for Window {
    type Event = MessageEvent;

    fn on_message(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "message", callback)
    }
}

impl OnMessage for Worker {
    type Event = MessageEvent;

    fn on_message(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "message", callback)
    }
}

/// Listening to `messageerror` events.
pub trait OnMessageerror {
    /// The interface of the `messageerror` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `messageerror` event, until the listener is dropped.
    fn on_messageerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnMessageerror for BroadcastChannel {
    type Event = MessageEvent;

    fn on_messageerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "messageerror", callback)
    }
}

impl OnMessageerror for DedicatedWorkerGlobalScope {
    type Event = MessageEvent;

    fn on_messageerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "messageerror", callback)
    }
}

impl OnMessageerror for MessagePort {
    type Event = MessageEvent;

    fn on_messageerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "messageerror", callback)
    }
}

impl OnMessageerror for ServiceWorkerContainer {
    type Event = MessageEvent;

    fn on_messageerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "messageerror", callback)
    }
}

impl OnMessageerror for ServiceWorkerGlobalScope {
    type Event = ExtendableMessageEvent;

    fn on_messageerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "messageerror", callback)
    }
}

impl OnMessageerror for Window {
    type Event = MessageEvent;

    fn on_messageerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "messageerror", callback)
    }
}

impl OnMessageerror for Worker {
    type Event = MessageEvent;

    fn on_messageerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "messageerror", callback)
    }
}

/// Listening to `midimessage` events.
pub trait OnMidimessage {
    /// The interface of the `midimessage` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `midimessage` event, until the listener is dropped.
    fn on_midimessage(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnMidimessage for MidiInput {
    type Event = MidiMessageEvent;

    fn on_midimessage(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "midimessage", callback)
    }
}
