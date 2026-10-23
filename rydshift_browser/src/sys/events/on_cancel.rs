// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `cancel` events.
pub trait OnCancel {
    /// The interface of the `cancel` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `cancel` event, until the listener is dropped.
    fn on_cancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnCancel for Animation {
    type Event = AnimationPlaybackEvent;

    fn on_cancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "cancel", callback)
    }
}

impl OnCancel for CloseWatcher {
    type Event = Event;

    fn on_cancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "cancel", callback)
    }
}

impl OnCancel for HtmlCameraElement {
    type Event = DomException;

    fn on_cancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "cancel", callback)
    }
}

impl OnCancel for HtmlDialogElement {
    type Event = Event;

    fn on_cancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "cancel", callback)
    }
}

impl OnCancel for HtmlInputElement {
    type Event = Event;

    fn on_cancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "cancel", callback)
    }
}

impl OnCancel for HtmlMicrophoneElement {
    type Event = DomException;

    fn on_cancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "cancel", callback)
    }
}

impl OnCancel for HtmlUserMediaElement {
    type Event = DomException;

    fn on_cancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "cancel", callback)
    }
}

/// Listening to `canmakepayment` events.
pub trait OnCanmakepayment {
    /// The interface of the `canmakepayment` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `canmakepayment` event, until the listener is dropped.
    fn on_canmakepayment(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnCanmakepayment for ServiceWorkerGlobalScope {
    type Event = CanMakePaymentEvent;

    fn on_canmakepayment(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "canmakepayment", callback)
    }
}

/// Listening to `canplay` events.
pub trait OnCanplay {
    /// The interface of the `canplay` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `canplay` event, until the listener is dropped.
    fn on_canplay(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnCanplay for HtmlMediaElement {
    type Event = Event;

    fn on_canplay(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "canplay", callback)
    }
}

/// Listening to `canplaythrough` events.
pub trait OnCanplaythrough {
    /// The interface of the `canplaythrough` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `canplaythrough` event, until the listener is dropped.
    fn on_canplaythrough(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnCanplaythrough for HtmlMediaElement {
    type Event = Event;

    fn on_canplaythrough(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "canplaythrough", callback)
    }
}

/// Listening to `capturehandlechange` events.
pub trait OnCapturehandlechange {
    /// The interface of the `capturehandlechange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `capturehandlechange` event, until the listener is dropped.
    fn on_capturehandlechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnCapturehandlechange for MediaStreamTrack {
    type Event = Event;

    fn on_capturehandlechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "capturehandlechange", callback)
    }
}
