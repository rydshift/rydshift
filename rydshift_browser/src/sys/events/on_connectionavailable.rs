// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `connectionavailable` events.
pub trait OnConnectionavailable {
    /// The interface of the `connectionavailable` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `connectionavailable` event, until the listener is dropped.
    fn on_connectionavailable(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnConnectionavailable for PresentationConnectionList {
    type Event = PresentationConnectionAvailableEvent;

    fn on_connectionavailable(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "connectionavailable", callback)
    }
}

impl OnConnectionavailable for PresentationRequest {
    type Event = PresentationConnectionAvailableEvent;

    fn on_connectionavailable(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "connectionavailable", callback)
    }
}

/// Listening to `connectionstatechange` events.
pub trait OnConnectionstatechange {
    /// The interface of the `connectionstatechange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `connectionstatechange` event, until the listener is dropped.
    fn on_connectionstatechange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnConnectionstatechange for RtcPeerConnection {
    type Event = Event;

    fn on_connectionstatechange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "connectionstatechange", callback)
    }
}

/// Listening to `contentdelete` events.
pub trait OnContentdelete {
    /// The interface of the `contentdelete` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `contentdelete` event, until the listener is dropped.
    fn on_contentdelete(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnContentdelete for ServiceWorkerGlobalScope {
    type Event = ContentIndexEvent;

    fn on_contentdelete(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "contentdelete", callback)
    }
}

/// Listening to `contentvisibilityautostatechange` events.
pub trait OnContentvisibilityautostatechange {
    /// The interface of the `contentvisibilityautostatechange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `contentvisibilityautostatechange` event, until the listener is dropped.
    fn on_contentvisibilityautostatechange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnContentvisibilityautostatechange for Element {
    type Event = ContentVisibilityAutoStateChangeEvent;

    fn on_contentvisibilityautostatechange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "contentvisibilityautostatechange", callback)
    }
}

/// Listening to `contextlost` events.
pub trait OnContextlost {
    /// The interface of the `contextlost` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `contextlost` event, until the listener is dropped.
    fn on_contextlost(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnContextlost for HtmlCanvasElement {
    type Event = Event;

    fn on_contextlost(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "contextlost", callback)
    }
}

impl OnContextlost for OffscreenCanvas {
    type Event = Event;

    fn on_contextlost(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "contextlost", callback)
    }
}

/// Listening to `contextmenu` events.
pub trait OnContextmenu {
    /// The interface of the `contextmenu` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `contextmenu` event, until the listener is dropped.
    fn on_contextmenu(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnContextmenu for HtmlElement {
    type Event = MouseEvent;

    fn on_contextmenu(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "contextmenu", callback)
    }
}

impl OnContextmenu for MathMlElement {
    type Event = MouseEvent;

    fn on_contextmenu(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "contextmenu", callback)
    }
}

impl OnContextmenu for SvgElement {
    type Event = MouseEvent;

    fn on_contextmenu(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "contextmenu", callback)
    }
}

/// Listening to `contextoverflow` events.
pub trait OnContextoverflow {
    /// The interface of the `contextoverflow` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `contextoverflow` event, until the listener is dropped.
    fn on_contextoverflow(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnContextoverflow for LanguageModel {
    type Event = Event;

    fn on_contextoverflow(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "contextoverflow", callback)
    }
}

/// Listening to `contextrestored` events.
pub trait OnContextrestored {
    /// The interface of the `contextrestored` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `contextrestored` event, until the listener is dropped.
    fn on_contextrestored(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnContextrestored for HtmlCanvasElement {
    type Event = Event;

    fn on_contextrestored(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "contextrestored", callback)
    }
}

impl OnContextrestored for OffscreenCanvas {
    type Event = Event;

    fn on_contextrestored(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "contextrestored", callback)
    }
}

/// Listening to `controllerchange` events.
pub trait OnControllerchange {
    /// The interface of the `controllerchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `controllerchange` event, until the listener is dropped.
    fn on_controllerchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnControllerchange for ServiceWorkerContainer {
    type Event = Event;

    fn on_controllerchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "controllerchange", callback)
    }
}
