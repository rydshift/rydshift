// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `squeezestart` events.
pub trait OnSqueezestart {
    /// The interface of the `squeezestart` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `squeezestart` event, until the listener is dropped.
    fn on_squeezestart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnSqueezestart for XrSession {
    type Event = XrInputSourceEvent;

    fn on_squeezestart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "squeezestart", callback)
    }
}

/// Listening to `stalled` events.
pub trait OnStalled {
    /// The interface of the `stalled` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `stalled` event, until the listener is dropped.
    fn on_stalled(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnStalled for HtmlMediaElement {
    type Event = Event;

    fn on_stalled(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "stalled", callback)
    }
}

/// Listening to `start` events.
pub trait OnStart {
    /// The interface of the `start` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `start` event, until the listener is dropped.
    fn on_start(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnStart for MediaRecorder {
    type Event = Event;

    fn on_start(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "start", callback)
    }
}

impl OnStart for SpeechRecognition {
    type Event = Event;

    fn on_start(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "start", callback)
    }
}

impl OnStart for SpeechSynthesisUtterance {
    type Event = SpeechSynthesisEvent;

    fn on_start(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "start", callback)
    }
}

/// Listening to `startstreaming` events.
pub trait OnStartstreaming {
    /// The interface of the `startstreaming` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `startstreaming` event, until the listener is dropped.
    fn on_startstreaming(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnStartstreaming for ManagedMediaSource {
    type Event = Event;

    fn on_startstreaming(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "startstreaming", callback)
    }
}

/// Listening to `statechange` events.
pub trait OnStatechange {
    /// The interface of the `statechange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `statechange` event, until the listener is dropped.
    fn on_statechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnStatechange for BaseAudioContext {
    type Event = Event;

    fn on_statechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "statechange", callback)
    }
}

impl OnStatechange for MidiAccess {
    type Event = MidiConnectionEvent;

    fn on_statechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "statechange", callback)
    }
}

impl OnStatechange for MidiPort {
    type Event = MidiConnectionEvent;

    fn on_statechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "statechange", callback)
    }
}

impl OnStatechange for RtcDtlsTransport {
    type Event = Event;

    fn on_statechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "statechange", callback)
    }
}

impl OnStatechange for RtcIceTransport {
    type Event = Event;

    fn on_statechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "statechange", callback)
    }
}

impl OnStatechange for RtcSctpTransport {
    type Event = Event;

    fn on_statechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "statechange", callback)
    }
}

impl OnStatechange for ServiceWorker {
    type Event = Event;

    fn on_statechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "statechange", callback)
    }
}

/// Listening to `stop` events.
pub trait OnStop {
    /// The interface of the `stop` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `stop` event, until the listener is dropped.
    fn on_stop(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnStop for MediaRecorder {
    type Event = Event;

    fn on_stop(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "stop", callback)
    }
}

/// Listening to `storage` events.
pub trait OnStorage {
    /// The interface of the `storage` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `storage` event, until the listener is dropped.
    fn on_storage(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnStorage for Window {
    type Event = StorageEvent;

    fn on_storage(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "storage", callback)
    }
}

/// Listening to `stream` events.
pub trait OnStream {
    /// The interface of the `stream` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `stream` event, until the listener is dropped.
    fn on_stream(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnStream for HtmlUserMediaElement {
    type Event = Event;

    fn on_stream(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "stream", callback)
    }
}
