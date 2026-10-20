// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `webglcontextrestored` events.
pub trait OnWebglcontextrestored {
    /// The interface of the `webglcontextrestored` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `webglcontextrestored` event, until the listener is dropped.
    fn on_webglcontextrestored(&self, callback: impl FnMut(Self::Event) + 'static)
    -> EventListener;
}

impl OnWebglcontextrestored for HtmlCanvasElement {
    type Event = WebGlContextEvent;

    fn on_webglcontextrestored(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "webglcontextrestored", callback)
    }
}

/// Listening to `wheel` events.
pub trait OnWheel {
    /// The interface of the `wheel` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `wheel` event, until the listener is dropped.
    fn on_wheel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnWheel for HtmlElement {
    type Event = WheelEvent;

    fn on_wheel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "wheel", callback)
    }
}

impl OnWheel for MathMlElement {
    type Event = WheelEvent;

    fn on_wheel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "wheel", callback)
    }
}

impl OnWheel for SvgElement {
    type Event = WheelEvent;

    fn on_wheel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "wheel", callback)
    }
}

/// Listening to `zoomlevelchange` events.
pub trait OnZoomlevelchange {
    /// The interface of the `zoomlevelchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `zoomlevelchange` event, until the listener is dropped.
    fn on_zoomlevelchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnZoomlevelchange for CaptureController {
    type Event = Event;

    fn on_zoomlevelchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "zoomlevelchange", callback)
    }
}
