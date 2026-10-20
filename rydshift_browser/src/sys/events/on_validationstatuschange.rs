// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `validationstatuschange` events.
pub trait OnValidationstatuschange {
    /// The interface of the `validationstatuschange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `validationstatuschange` event, until the listener is dropped.
    fn on_validationstatuschange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnValidationstatuschange for HtmlGeolocationElement {
    type Event = Event;

    fn on_validationstatuschange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "validationstatuschange", callback)
    }
}

/// Listening to `versionchange` events.
pub trait OnVersionchange {
    /// The interface of the `versionchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `versionchange` event, until the listener is dropped.
    fn on_versionchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnVersionchange for IdbDatabase {
    type Event = IdbVersionChangeEvent;

    fn on_versionchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "versionchange", callback)
    }
}

/// Listening to `visibilitychange` events.
pub trait OnVisibilitychange {
    /// The interface of the `visibilitychange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `visibilitychange` event, until the listener is dropped.
    fn on_visibilitychange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnVisibilitychange for Document {
    type Event = Event;

    fn on_visibilitychange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "visibilitychange", callback)
    }
}

impl OnVisibilitychange for XrSession {
    type Event = XrSessionEvent;

    fn on_visibilitychange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "visibilitychange", callback)
    }
}

/// Listening to `visibilitymaskchange` events.
pub trait OnVisibilitymaskchange {
    /// The interface of the `visibilitymaskchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `visibilitymaskchange` event, until the listener is dropped.
    fn on_visibilitymaskchange(&self, callback: impl FnMut(Self::Event) + 'static)
    -> EventListener;
}

impl OnVisibilitymaskchange for XrSession {
    type Event = XrVisibilityMaskChangeEvent;

    fn on_visibilitymaskchange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "visibilitymaskchange", callback)
    }
}

/// Listening to `voiceschanged` events.
pub trait OnVoiceschanged {
    /// The interface of the `voiceschanged` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `voiceschanged` event, until the listener is dropped.
    fn on_voiceschanged(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnVoiceschanged for SpeechSynthesis {
    type Event = Event;

    fn on_voiceschanged(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "voiceschanged", callback)
    }
}

/// Listening to `volumechange` events.
pub trait OnVolumechange {
    /// The interface of the `volumechange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `volumechange` event, until the listener is dropped.
    fn on_volumechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnVolumechange for HtmlMediaElement {
    type Event = Event;

    fn on_volumechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "volumechange", callback)
    }
}

/// Listening to `waiting` events.
pub trait OnWaiting {
    /// The interface of the `waiting` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `waiting` event, until the listener is dropped.
    fn on_waiting(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnWaiting for HtmlMediaElement {
    type Event = Event;

    fn on_waiting(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "waiting", callback)
    }
}

/// Listening to `waitingforkey` events.
pub trait OnWaitingforkey {
    /// The interface of the `waitingforkey` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `waitingforkey` event, until the listener is dropped.
    fn on_waitingforkey(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnWaitingforkey for HtmlMediaElement {
    type Event = Event;

    fn on_waitingforkey(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "waitingforkey", callback)
    }
}

/// Listening to `webglcontextcreationerror` events.
pub trait OnWebglcontextcreationerror {
    /// The interface of the `webglcontextcreationerror` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `webglcontextcreationerror` event, until the listener is dropped.
    fn on_webglcontextcreationerror(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnWebglcontextcreationerror for HtmlCanvasElement {
    type Event = WebGlContextEvent;

    fn on_webglcontextcreationerror(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "webglcontextcreationerror", callback)
    }
}

/// Listening to `webglcontextlost` events.
pub trait OnWebglcontextlost {
    /// The interface of the `webglcontextlost` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `webglcontextlost` event, until the listener is dropped.
    fn on_webglcontextlost(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnWebglcontextlost for HtmlCanvasElement {
    type Event = WebGlContextEvent;

    fn on_webglcontextlost(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "webglcontextlost", callback)
    }
}
