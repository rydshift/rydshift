// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `pause` events.
pub trait OnPause {
    /// The interface of the `pause` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `pause` event, until the listener is dropped.
    fn on_pause(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPause for HtmlMediaElement {
    type Event = Event;

    fn on_pause(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pause", callback)
    }
}

impl OnPause for MediaRecorder {
    type Event = Event;

    fn on_pause(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pause", callback)
    }
}

impl OnPause for SpeechSynthesisUtterance {
    type Event = SpeechSynthesisEvent;

    fn on_pause(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pause", callback)
    }
}

/// Listening to `payerdetailchange` events.
pub trait OnPayerdetailchange {
    /// The interface of the `payerdetailchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `payerdetailchange` event, until the listener is dropped.
    fn on_payerdetailchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPayerdetailchange for PaymentResponse {
    type Event = PaymentRequestUpdateEvent;

    fn on_payerdetailchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "payerdetailchange", callback)
    }
}

/// Listening to `paymentmethodchange` events.
pub trait OnPaymentmethodchange {
    /// The interface of the `paymentmethodchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `paymentmethodchange` event, until the listener is dropped.
    fn on_paymentmethodchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPaymentmethodchange for PaymentRequest {
    type Event = PaymentMethodChangeEvent;

    fn on_paymentmethodchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "paymentmethodchange", callback)
    }
}

/// Listening to `paymentrequest` events.
pub trait OnPaymentrequest {
    /// The interface of the `paymentrequest` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `paymentrequest` event, until the listener is dropped.
    fn on_paymentrequest(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPaymentrequest for ServiceWorkerGlobalScope {
    type Event = PaymentRequestEvent;

    fn on_paymentrequest(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "paymentrequest", callback)
    }
}

/// Listening to `periodicsync` events.
pub trait OnPeriodicsync {
    /// The interface of the `periodicsync` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `periodicsync` event, until the listener is dropped.
    fn on_periodicsync(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPeriodicsync for ServiceWorkerGlobalScope {
    type Event = PeriodicSyncEvent;

    fn on_periodicsync(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "periodicsync", callback)
    }
}

/// Listening to `play` events.
pub trait OnPlay {
    /// The interface of the `play` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `play` event, until the listener is dropped.
    fn on_play(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPlay for HtmlMediaElement {
    type Event = Event;

    fn on_play(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "play", callback)
    }
}

/// Listening to `playing` events.
pub trait OnPlaying {
    /// The interface of the `playing` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `playing` event, until the listener is dropped.
    fn on_playing(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPlaying for HtmlMediaElement {
    type Event = Event;

    fn on_playing(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "playing", callback)
    }
}

/// Listening to `pointercancel` events.
pub trait OnPointercancel {
    /// The interface of the `pointercancel` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `pointercancel` event, until the listener is dropped.
    fn on_pointercancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPointercancel for HtmlElement {
    type Event = PointerEvent;

    fn on_pointercancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointercancel", callback)
    }
}

impl OnPointercancel for MathMlElement {
    type Event = PointerEvent;

    fn on_pointercancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointercancel", callback)
    }
}

impl OnPointercancel for SvgElement {
    type Event = PointerEvent;

    fn on_pointercancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointercancel", callback)
    }
}

/// Listening to `pointerdown` events.
pub trait OnPointerdown {
    /// The interface of the `pointerdown` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `pointerdown` event, until the listener is dropped.
    fn on_pointerdown(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPointerdown for HtmlElement {
    type Event = PointerEvent;

    fn on_pointerdown(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerdown", callback)
    }
}

impl OnPointerdown for MathMlElement {
    type Event = PointerEvent;

    fn on_pointerdown(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerdown", callback)
    }
}

impl OnPointerdown for SvgElement {
    type Event = PointerEvent;

    fn on_pointerdown(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerdown", callback)
    }
}
