// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `dragenter` events.
pub trait OnDragenter {
    /// The interface of the `dragenter` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `dragenter` event, until the listener is dropped.
    fn on_dragenter(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDragenter for HtmlElement {
    type Event = DragEvent;

    fn on_dragenter(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dragenter", callback)
    }
}

/// Listening to `dragleave` events.
pub trait OnDragleave {
    /// The interface of the `dragleave` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `dragleave` event, until the listener is dropped.
    fn on_dragleave(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDragleave for HtmlElement {
    type Event = DragEvent;

    fn on_dragleave(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dragleave", callback)
    }
}

/// Listening to `dragover` events.
pub trait OnDragover {
    /// The interface of the `dragover` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `dragover` event, until the listener is dropped.
    fn on_dragover(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDragover for HtmlElement {
    type Event = DragEvent;

    fn on_dragover(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dragover", callback)
    }
}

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
