// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `compositionstart` events.
pub trait OnCompositionstart {
    /// The interface of the `compositionstart` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `compositionstart` event, until the listener is dropped.
    fn on_compositionstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnCompositionstart for EditContext {
    type Event = CompositionEvent;

    fn on_compositionstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "compositionstart", callback)
    }
}

impl OnCompositionstart for Element {
    type Event = CompositionEvent;

    fn on_compositionstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "compositionstart", callback)
    }
}

/// Listening to `compositionupdate` events.
pub trait OnCompositionupdate {
    /// The interface of the `compositionupdate` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `compositionupdate` event, until the listener is dropped.
    fn on_compositionupdate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnCompositionupdate for Element {
    type Event = CompositionEvent;

    fn on_compositionupdate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "compositionupdate", callback)
    }
}

/// Listening to `configurationchange` events.
pub trait OnConfigurationchange {
    /// The interface of the `configurationchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `configurationchange` event, until the listener is dropped.
    fn on_configurationchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnConfigurationchange for MediaStreamTrack {
    type Event = Event;

    fn on_configurationchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "configurationchange", callback)
    }
}

/// Listening to `connect` events.
pub trait OnConnect {
    /// The interface of the `connect` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `connect` event, until the listener is dropped.
    fn on_connect(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnConnect for Hid {
    type Event = HidConnectionEvent;

    fn on_connect(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "connect", callback)
    }
}

impl OnConnect for PresentationConnection {
    type Event = Event;

    fn on_connect(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "connect", callback)
    }
}

impl OnConnect for RemotePlayback {
    type Event = Event;

    fn on_connect(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "connect", callback)
    }
}

impl OnConnect for SerialPort {
    type Event = Event;

    fn on_connect(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "connect", callback)
    }
}

impl OnConnect for SharedWorkerGlobalScope {
    type Event = MessageEvent;

    fn on_connect(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "connect", callback)
    }
}

impl OnConnect for Usb {
    type Event = UsbConnectionEvent;

    fn on_connect(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "connect", callback)
    }
}

/// Listening to `connecting` events.
pub trait OnConnecting {
    /// The interface of the `connecting` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `connecting` event, until the listener is dropped.
    fn on_connecting(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnConnecting for RemotePlayback {
    type Event = Event;

    fn on_connecting(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "connecting", callback)
    }
}

/// Listening to `connectionavailable` events.
pub trait OnConnectionavailable {
    /// The interface of the `connectionavailable` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `connectionavailable` event, until the listener is dropped.
    fn on_connectionavailable(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnConnectionavailable for PresentationConnectionList {
    type Event = PresentationConnectionAvailableEvent;

    fn on_connectionavailable(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "connectionavailable", callback)
    }
}

impl OnConnectionavailable for PresentationRequest {
    type Event = PresentationConnectionAvailableEvent;

    fn on_connectionavailable(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "connectionavailable", callback)
    }
}

/// Listening to `connectionstatechange` events.
pub trait OnConnectionstatechange {
    /// The interface of the `connectionstatechange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `connectionstatechange` event, until the listener is dropped.
    fn on_connectionstatechange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnConnectionstatechange for RtcPeerConnection {
    type Event = Event;

    fn on_connectionstatechange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "connectionstatechange", callback)
    }
}
