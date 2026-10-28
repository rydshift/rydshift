// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `click` events.
pub trait OnClick {
    /// The interface of the `click` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `click` event, until the listener is dropped.
    fn on_click(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnClick for Element {
    type Event = MouseEvent;

    fn on_click(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "click", callback)
    }
}

impl OnClick for HtmlElement {
    type Event = MouseEvent;

    fn on_click(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "click", callback)
    }
}

impl OnClick for MathMlElement {
    type Event = MouseEvent;

    fn on_click(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "click", callback)
    }
}

impl OnClick for Notification {
    type Event = Event;

    fn on_click(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "click", callback)
    }
}

impl OnClick for SvgElement {
    type Event = MouseEvent;

    fn on_click(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "click", callback)
    }
}

/// Listening to `close` events.
pub trait OnClose {
    /// The interface of the `close` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `close` event, until the listener is dropped.
    fn on_close(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnClose for CloseWatcher {
    type Event = Event;

    fn on_close(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "close", callback)
    }
}

impl OnClose for HtmlDialogElement {
    type Event = Event;

    fn on_close(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "close", callback)
    }
}

impl OnClose for IdbDatabase {
    type Event = Event;

    fn on_close(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "close", callback)
    }
}

impl OnClose for Notification {
    type Event = Event;

    fn on_close(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "close", callback)
    }
}

impl OnClose for PresentationConnection {
    type Event = PresentationConnectionCloseEvent;

    fn on_close(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "close", callback)
    }
}

impl OnClose for RtcDataChannel {
    type Event = Event;

    fn on_close(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "close", callback)
    }
}

impl OnClose for WebSocket {
    type Event = CloseEvent;

    fn on_close(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "close", callback)
    }
}

/// Listening to `closing` events.
pub trait OnClosing {
    /// The interface of the `closing` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `closing` event, until the listener is dropped.
    fn on_closing(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnClosing for RtcDataChannel {
    type Event = Event;

    fn on_closing(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "closing", callback)
    }
}

/// Listening to `command` events.
pub trait OnCommand {
    /// The interface of the `command` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `command` event, until the listener is dropped.
    fn on_command(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnCommand for HtmlElement {
    type Event = CommandEvent;

    fn on_command(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "command", callback)
    }
}

/// Listening to `complete` events.
pub trait OnComplete {
    /// The interface of the `complete` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `complete` event, until the listener is dropped.
    fn on_complete(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnComplete for IdbTransaction {
    type Event = Event;

    fn on_complete(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "complete", callback)
    }
}

impl OnComplete for OfflineAudioContext {
    type Event = OfflineAudioCompletionEvent;

    fn on_complete(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "complete", callback)
    }
}

/// Listening to `compositionend` events.
pub trait OnCompositionend {
    /// The interface of the `compositionend` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `compositionend` event, until the listener is dropped.
    fn on_compositionend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnCompositionend for EditContext {
    type Event = CompositionEvent;

    fn on_compositionend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "compositionend", callback)
    }
}

impl OnCompositionend for Element {
    type Event = CompositionEvent;

    fn on_compositionend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "compositionend", callback)
    }
}
