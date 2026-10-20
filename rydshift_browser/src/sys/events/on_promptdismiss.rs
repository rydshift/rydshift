// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `promptdismiss` events.
pub trait OnPromptdismiss {
    /// The interface of the `promptdismiss` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `promptdismiss` event, until the listener is dropped.
    fn on_promptdismiss(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPromptdismiss for HtmlGeolocationElement {
    type Event = Event;

    fn on_promptdismiss(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "promptdismiss", callback)
    }
}

/// Listening to `push` events.
pub trait OnPush {
    /// The interface of the `push` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `push` event, until the listener is dropped.
    fn on_push(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPush for ServiceWorkerGlobalScope {
    type Event = PushEvent;

    fn on_push(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "push", callback)
    }
}

/// Listening to `pushsubscriptionchange` events.
pub trait OnPushsubscriptionchange {
    /// The interface of the `pushsubscriptionchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `pushsubscriptionchange` event, until the listener is dropped.
    fn on_pushsubscriptionchange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnPushsubscriptionchange for ServiceWorkerGlobalScope {
    type Event = PushSubscriptionChangeEvent;

    fn on_pushsubscriptionchange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "pushsubscriptionchange", callback)
    }
}

/// Listening to `ratechange` events.
pub trait OnRatechange {
    /// The interface of the `ratechange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `ratechange` event, until the listener is dropped.
    fn on_ratechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnRatechange for HtmlMediaElement {
    type Event = Event;

    fn on_ratechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "ratechange", callback)
    }
}

/// Listening to `reading` events.
pub trait OnReading {
    /// The interface of the `reading` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `reading` event, until the listener is dropped.
    fn on_reading(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnReading for NdefReader {
    type Event = NdefReadingEvent;

    fn on_reading(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "reading", callback)
    }
}

impl OnReading for Sensor {
    type Event = Event;

    fn on_reading(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "reading", callback)
    }
}

/// Listening to `readingerror` events.
pub trait OnReadingerror {
    /// The interface of the `readingerror` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `readingerror` event, until the listener is dropped.
    fn on_readingerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnReadingerror for NdefReader {
    type Event = Event;

    fn on_readingerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "readingerror", callback)
    }
}

/// Listening to `readystatechange` events.
pub trait OnReadystatechange {
    /// The interface of the `readystatechange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `readystatechange` event, until the listener is dropped.
    fn on_readystatechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnReadystatechange for Document {
    type Event = Event;

    fn on_readystatechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "readystatechange", callback)
    }
}

impl OnReadystatechange for XmlHttpRequest {
    type Event = Event;

    fn on_readystatechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "readystatechange", callback)
    }
}

/// Listening to `redraw` events.
pub trait OnRedraw {
    /// The interface of the `redraw` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `redraw` event, until the listener is dropped.
    fn on_redraw(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnRedraw for XrCubeLayer {
    type Event = XrLayerEvent;

    fn on_redraw(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "redraw", callback)
    }
}

impl OnRedraw for XrCylinderLayer {
    type Event = XrLayerEvent;

    fn on_redraw(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "redraw", callback)
    }
}

impl OnRedraw for XrEquirectLayer {
    type Event = XrLayerEvent;

    fn on_redraw(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "redraw", callback)
    }
}

impl OnRedraw for XrQuadLayer {
    type Event = XrLayerEvent;

    fn on_redraw(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "redraw", callback)
    }
}

/// Listening to `reflectionchange` events.
pub trait OnReflectionchange {
    /// The interface of the `reflectionchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `reflectionchange` event, until the listener is dropped.
    fn on_reflectionchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnReflectionchange for XrLightProbe {
    type Event = Event;

    fn on_reflectionchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "reflectionchange", callback)
    }
}
