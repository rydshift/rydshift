// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `mouseup` events.
pub trait OnMouseup {
    /// The interface of the `mouseup` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `mouseup` event, until the listener is dropped.
    fn on_mouseup(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnMouseup for HtmlElement {
    type Event = MouseEvent;

    fn on_mouseup(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mouseup", callback)
    }
}

impl OnMouseup for MathMlElement {
    type Event = MouseEvent;

    fn on_mouseup(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mouseup", callback)
    }
}

impl OnMouseup for SvgElement {
    type Event = MouseEvent;

    fn on_mouseup(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mouseup", callback)
    }
}

/// Listening to `mute` events.
pub trait OnMute {
    /// The interface of the `mute` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `mute` event, until the listener is dropped.
    fn on_mute(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnMute for MediaStreamTrack {
    type Event = Event;

    fn on_mute(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mute", callback)
    }
}

/// Listening to `navigate` events.
pub trait OnNavigate {
    /// The interface of the `navigate` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `navigate` event, until the listener is dropped.
    fn on_navigate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnNavigate for Navigation {
    type Event = NavigateEvent;

    fn on_navigate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "navigate", callback)
    }
}

/// Listening to `navigateerror` events.
pub trait OnNavigateerror {
    /// The interface of the `navigateerror` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `navigateerror` event, until the listener is dropped.
    fn on_navigateerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnNavigateerror for Navigation {
    type Event = ErrorEvent;

    fn on_navigateerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "navigateerror", callback)
    }
}

/// Listening to `navigatesuccess` events.
pub trait OnNavigatesuccess {
    /// The interface of the `navigatesuccess` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `navigatesuccess` event, until the listener is dropped.
    fn on_navigatesuccess(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnNavigatesuccess for Navigation {
    type Event = Event;

    fn on_navigatesuccess(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "navigatesuccess", callback)
    }
}

/// Listening to `negotiationneeded` events.
pub trait OnNegotiationneeded {
    /// The interface of the `negotiationneeded` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `negotiationneeded` event, until the listener is dropped.
    fn on_negotiationneeded(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnNegotiationneeded for RtcPeerConnection {
    type Event = Event;

    fn on_negotiationneeded(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "negotiationneeded", callback)
    }
}

/// Listening to `nomatch` events.
pub trait OnNomatch {
    /// The interface of the `nomatch` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `nomatch` event, until the listener is dropped.
    fn on_nomatch(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnNomatch for SpeechRecognition {
    type Event = SpeechRecognitionEvent;

    fn on_nomatch(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "nomatch", callback)
    }
}

/// Listening to `notificationclick` events.
pub trait OnNotificationclick {
    /// The interface of the `notificationclick` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `notificationclick` event, until the listener is dropped.
    fn on_notificationclick(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnNotificationclick for ServiceWorkerGlobalScope {
    type Event = NotificationEvent;

    fn on_notificationclick(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "notificationclick", callback)
    }
}

/// Listening to `notificationclose` events.
pub trait OnNotificationclose {
    /// The interface of the `notificationclose` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `notificationclose` event, until the listener is dropped.
    fn on_notificationclose(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnNotificationclose for ServiceWorkerGlobalScope {
    type Event = NotificationEvent;

    fn on_notificationclose(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "notificationclose", callback)
    }
}

/// Listening to `offline` events.
pub trait OnOffline {
    /// The interface of the `offline` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `offline` event, until the listener is dropped.
    fn on_offline(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnOffline for Window {
    type Event = Event;

    fn on_offline(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "offline", callback)
    }
}

impl OnOffline for WorkerGlobalScope {
    type Event = Event;

    fn on_offline(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "offline", callback)
    }
}
