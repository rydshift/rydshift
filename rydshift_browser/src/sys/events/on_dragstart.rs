// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `dragstart` events.
pub trait OnDragstart {
    /// The interface of the `dragstart` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `dragstart` event, until the listener is dropped.
    fn on_dragstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDragstart for HtmlElement {
    type Event = DragEvent;

    fn on_dragstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dragstart", callback)
    }
}

/// Listening to `drop` events.
pub trait OnDrop {
    /// The interface of the `drop` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `drop` event, until the listener is dropped.
    fn on_drop(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDrop for HtmlElement {
    type Event = DragEvent;

    fn on_drop(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "drop", callback)
    }
}

/// Listening to `durationchange` events.
pub trait OnDurationchange {
    /// The interface of the `durationchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `durationchange` event, until the listener is dropped.
    fn on_durationchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDurationchange for HtmlMediaElement {
    type Event = Event;

    fn on_durationchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "durationchange", callback)
    }
}

/// Listening to `emptied` events.
pub trait OnEmptied {
    /// The interface of the `emptied` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `emptied` event, until the listener is dropped.
    fn on_emptied(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnEmptied for HtmlMediaElement {
    type Event = Event;

    fn on_emptied(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "emptied", callback)
    }
}

/// Listening to `encrypted` events.
pub trait OnEncrypted {
    /// The interface of the `encrypted` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `encrypted` event, until the listener is dropped.
    fn on_encrypted(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnEncrypted for HtmlMediaElement {
    type Event = MediaEncryptedEvent;

    fn on_encrypted(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "encrypted", callback)
    }
}

/// Listening to `end` events.
pub trait OnEnd {
    /// The interface of the `end` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `end` event, until the listener is dropped.
    fn on_end(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnEnd for SpeechRecognition {
    type Event = Event;

    fn on_end(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "end", callback)
    }
}

impl OnEnd for SpeechSynthesisUtterance {
    type Event = SpeechSynthesisEvent;

    fn on_end(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "end", callback)
    }
}

impl OnEnd for XrSession {
    type Event = XrSessionEvent;

    fn on_end(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "end", callback)
    }
}

/// Listening to `ended` events.
pub trait OnEnded {
    /// The interface of the `ended` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `ended` event, until the listener is dropped.
    fn on_ended(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnEnded for AudioScheduledSourceNode {
    type Event = Event;

    fn on_ended(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "ended", callback)
    }
}

impl OnEnded for HtmlMediaElement {
    type Event = Event;

    fn on_ended(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "ended", callback)
    }
}

impl OnEnded for MediaStreamTrack {
    type Event = Event;

    fn on_ended(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "ended", callback)
    }
}

/// Listening to `endstreaming` events.
pub trait OnEndstreaming {
    /// The interface of the `endstreaming` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `endstreaming` event, until the listener is dropped.
    fn on_endstreaming(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnEndstreaming for ManagedMediaSource {
    type Event = Event;

    fn on_endstreaming(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "endstreaming", callback)
    }
}

/// Listening to `enter` events.
pub trait OnEnter {
    /// The interface of the `enter` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `enter` event, until the listener is dropped.
    fn on_enter(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnEnter for DocumentPictureInPicture {
    type Event = DocumentPictureInPictureEvent;

    fn on_enter(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "enter", callback)
    }
}

impl OnEnter for TextTrackCue {
    type Event = Event;

    fn on_enter(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "enter", callback)
    }
}
