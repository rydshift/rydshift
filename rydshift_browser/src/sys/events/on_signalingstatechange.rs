// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `signalingstatechange` events.
pub trait OnSignalingstatechange {
    /// The interface of the `signalingstatechange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `signalingstatechange` event, until the listener is dropped.
    fn on_signalingstatechange(&self, callback: impl FnMut(Self::Event) + 'static)
    -> EventListener;
}

impl OnSignalingstatechange for RtcPeerConnection {
    type Event = Event;

    fn on_signalingstatechange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "signalingstatechange", callback)
    }
}

/// Listening to `sinkchange` events.
pub trait OnSinkchange {
    /// The interface of the `sinkchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `sinkchange` event, until the listener is dropped.
    fn on_sinkchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnSinkchange for AudioContext {
    type Event = Event;

    fn on_sinkchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "sinkchange", callback)
    }
}

/// Listening to `slotchange` events.
pub trait OnSlotchange {
    /// The interface of the `slotchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `slotchange` event, until the listener is dropped.
    fn on_slotchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnSlotchange for HtmlSlotElement {
    type Event = Event;

    fn on_slotchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "slotchange", callback)
    }
}

/// Listening to `soundend` events.
pub trait OnSoundend {
    /// The interface of the `soundend` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `soundend` event, until the listener is dropped.
    fn on_soundend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnSoundend for SpeechRecognition {
    type Event = Event;

    fn on_soundend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "soundend", callback)
    }
}

/// Listening to `soundstart` events.
pub trait OnSoundstart {
    /// The interface of the `soundstart` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `soundstart` event, until the listener is dropped.
    fn on_soundstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnSoundstart for SpeechRecognition {
    type Event = Event;

    fn on_soundstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "soundstart", callback)
    }
}

/// Listening to `sourceclose` events.
pub trait OnSourceclose {
    /// The interface of the `sourceclose` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `sourceclose` event, until the listener is dropped.
    fn on_sourceclose(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnSourceclose for MediaSource {
    type Event = Event;

    fn on_sourceclose(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "sourceclose", callback)
    }
}

/// Listening to `sourceended` events.
pub trait OnSourceended {
    /// The interface of the `sourceended` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `sourceended` event, until the listener is dropped.
    fn on_sourceended(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnSourceended for MediaSource {
    type Event = Event;

    fn on_sourceended(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "sourceended", callback)
    }
}

/// Listening to `sourceopen` events.
pub trait OnSourceopen {
    /// The interface of the `sourceopen` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `sourceopen` event, until the listener is dropped.
    fn on_sourceopen(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnSourceopen for MediaSource {
    type Event = Event;

    fn on_sourceopen(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "sourceopen", callback)
    }
}

/// Listening to `speechend` events.
pub trait OnSpeechend {
    /// The interface of the `speechend` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `speechend` event, until the listener is dropped.
    fn on_speechend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnSpeechend for SpeechRecognition {
    type Event = Event;

    fn on_speechend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "speechend", callback)
    }
}

/// Listening to `speechstart` events.
pub trait OnSpeechstart {
    /// The interface of the `speechstart` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `speechstart` event, until the listener is dropped.
    fn on_speechstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnSpeechstart for SpeechRecognition {
    type Event = Event;

    fn on_speechstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "speechstart", callback)
    }
}

/// Listening to `squeeze` events.
pub trait OnSqueeze {
    /// The interface of the `squeeze` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `squeeze` event, until the listener is dropped.
    fn on_squeeze(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnSqueeze for XrSession {
    type Event = XrInputSourceEvent;

    fn on_squeeze(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "squeeze", callback)
    }
}

/// Listening to `squeezeend` events.
pub trait OnSqueezeend {
    /// The interface of the `squeezeend` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `squeezeend` event, until the listener is dropped.
    fn on_squeezeend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnSqueezeend for XrSession {
    type Event = XrInputSourceEvent;

    fn on_squeezeend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "squeezeend", callback)
    }
}
