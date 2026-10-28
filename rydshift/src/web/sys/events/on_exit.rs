// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `exit` events.
pub trait OnExit {
    /// The interface of the `exit` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `exit` event, until the listener is dropped.
    fn on_exit(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnExit for TextTrackCue {
    type Event = Event;

    fn on_exit(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "exit", callback)
    }
}

/// Listening to `fetch` events.
pub trait OnFetch {
    /// The interface of the `fetch` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `fetch` event, until the listener is dropped.
    fn on_fetch(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnFetch for ServiceWorkerGlobalScope {
    type Event = FetchEvent;

    fn on_fetch(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "fetch", callback)
    }
}

/// Listening to `finish` events.
pub trait OnFinish {
    /// The interface of the `finish` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `finish` event, until the listener is dropped.
    fn on_finish(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnFinish for Animation {
    type Event = AnimationPlaybackEvent;

    fn on_finish(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "finish", callback)
    }
}

/// Listening to `focus` events.
pub trait OnFocus {
    /// The interface of the `focus` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `focus` event, until the listener is dropped.
    fn on_focus(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnFocus for Element {
    type Event = FocusEvent;

    fn on_focus(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "focus", callback)
    }
}

impl OnFocus for HtmlElement {
    type Event = Event;

    fn on_focus(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "focus", callback)
    }
}

impl OnFocus for Window {
    type Event = Event;

    fn on_focus(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "focus", callback)
    }
}

/// Listening to `focusin` events.
pub trait OnFocusin {
    /// The interface of the `focusin` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `focusin` event, until the listener is dropped.
    fn on_focusin(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnFocusin for Element {
    type Event = FocusEvent;

    fn on_focusin(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "focusin", callback)
    }
}

/// Listening to `focusout` events.
pub trait OnFocusout {
    /// The interface of the `focusout` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `focusout` event, until the listener is dropped.
    fn on_focusout(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnFocusout for Element {
    type Event = FocusEvent;

    fn on_focusout(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "focusout", callback)
    }
}

/// Listening to `formdata` events.
pub trait OnFormdata {
    /// The interface of the `formdata` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `formdata` event, until the listener is dropped.
    fn on_formdata(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnFormdata for HtmlFormElement {
    type Event = FormDataEvent;

    fn on_formdata(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "formdata", callback)
    }
}

/// Listening to `freeze` events.
pub trait OnFreeze {
    /// The interface of the `freeze` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `freeze` event, until the listener is dropped.
    fn on_freeze(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnFreeze for Document {
    type Event = Event;

    fn on_freeze(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "freeze", callback)
    }
}

/// Listening to `fullscreenchange` events.
pub trait OnFullscreenchange {
    /// The interface of the `fullscreenchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `fullscreenchange` event, until the listener is dropped.
    fn on_fullscreenchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnFullscreenchange for Element {
    type Event = Event;

    fn on_fullscreenchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "fullscreenchange", callback)
    }
}

/// Listening to `fullscreenerror` events.
pub trait OnFullscreenerror {
    /// The interface of the `fullscreenerror` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `fullscreenerror` event, until the listener is dropped.
    fn on_fullscreenerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnFullscreenerror for Element {
    type Event = Event;

    fn on_fullscreenerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "fullscreenerror", callback)
    }
}

/// Listening to `gamepadconnected` events.
pub trait OnGamepadconnected {
    /// The interface of the `gamepadconnected` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `gamepadconnected` event, until the listener is dropped.
    fn on_gamepadconnected(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnGamepadconnected for Window {
    type Event = GamepadEvent;

    fn on_gamepadconnected(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "gamepadconnected", callback)
    }
}
