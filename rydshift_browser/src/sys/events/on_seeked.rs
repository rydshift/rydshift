// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `seeked` events.
pub trait OnSeeked {
    /// The interface of the `seeked` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `seeked` event, until the listener is dropped.
    fn on_seeked(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnSeeked for HtmlMediaElement {
    type Event = Event;

    fn on_seeked(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "seeked", callback)
    }
}

/// Listening to `seeking` events.
pub trait OnSeeking {
    /// The interface of the `seeking` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `seeking` event, until the listener is dropped.
    fn on_seeking(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnSeeking for HtmlMediaElement {
    type Event = Event;

    fn on_seeking(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "seeking", callback)
    }
}

/// Listening to `select` events.
pub trait OnSelect {
    /// The interface of the `select` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `select` event, until the listener is dropped.
    fn on_select(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnSelect for HtmlInputElement {
    type Event = Event;

    fn on_select(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "select", callback)
    }
}

impl OnSelect for HtmlTextAreaElement {
    type Event = Event;

    fn on_select(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "select", callback)
    }
}

impl OnSelect for XrSession {
    type Event = XrInputSourceEvent;

    fn on_select(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "select", callback)
    }
}

/// Listening to `selectedcandidatepairchange` events.
pub trait OnSelectedcandidatepairchange {
    /// The interface of the `selectedcandidatepairchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `selectedcandidatepairchange` event, until the listener is dropped.
    fn on_selectedcandidatepairchange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnSelectedcandidatepairchange for RtcIceTransport {
    type Event = Event;

    fn on_selectedcandidatepairchange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "selectedcandidatepairchange", callback)
    }
}

/// Listening to `selectend` events.
pub trait OnSelectend {
    /// The interface of the `selectend` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `selectend` event, until the listener is dropped.
    fn on_selectend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnSelectend for XrSession {
    type Event = XrInputSourceEvent;

    fn on_selectend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "selectend", callback)
    }
}

/// Listening to `selectstart` events.
pub trait OnSelectstart {
    /// The interface of the `selectstart` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `selectstart` event, until the listener is dropped.
    fn on_selectstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnSelectstart for HtmlElement {
    type Event = Event;

    fn on_selectstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "selectstart", callback)
    }
}

impl OnSelectstart for MathMlElement {
    type Event = Event;

    fn on_selectstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "selectstart", callback)
    }
}

impl OnSelectstart for SvgElement {
    type Event = Event;

    fn on_selectstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "selectstart", callback)
    }
}

impl OnSelectstart for XrSession {
    type Event = XrInputSourceEvent;

    fn on_selectstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "selectstart", callback)
    }
}

/// Listening to `shippingaddresschange` events.
pub trait OnShippingaddresschange {
    /// The interface of the `shippingaddresschange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `shippingaddresschange` event, until the listener is dropped.
    fn on_shippingaddresschange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnShippingaddresschange for PaymentRequest {
    type Event = PaymentRequestUpdateEvent;

    fn on_shippingaddresschange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "shippingaddresschange", callback)
    }
}

/// Listening to `shippingoptionchange` events.
pub trait OnShippingoptionchange {
    /// The interface of the `shippingoptionchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `shippingoptionchange` event, until the listener is dropped.
    fn on_shippingoptionchange(&self, callback: impl FnMut(Self::Event) + 'static)
    -> EventListener;
}

impl OnShippingoptionchange for PaymentRequest {
    type Event = PaymentRequestUpdateEvent;

    fn on_shippingoptionchange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "shippingoptionchange", callback)
    }
}

/// Listening to `show` events.
pub trait OnShow {
    /// The interface of the `show` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `show` event, until the listener is dropped.
    fn on_show(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnShow for Notification {
    type Event = Event;

    fn on_show(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "show", callback)
    }
}
