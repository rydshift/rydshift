// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `pointerrawupdate` events.
pub trait OnPointerrawupdate {
    /// The interface of the `pointerrawupdate` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `pointerrawupdate` event, until the listener is dropped.
    fn on_pointerrawupdate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPointerrawupdate for HtmlElement {
    type Event = PointerEvent;

    fn on_pointerrawupdate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerrawupdate", callback)
    }
}

impl OnPointerrawupdate for MathMlElement {
    type Event = PointerEvent;

    fn on_pointerrawupdate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerrawupdate", callback)
    }
}

impl OnPointerrawupdate for SvgElement {
    type Event = PointerEvent;

    fn on_pointerrawupdate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerrawupdate", callback)
    }
}

/// Listening to `pointerup` events.
pub trait OnPointerup {
    /// The interface of the `pointerup` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `pointerup` event, until the listener is dropped.
    fn on_pointerup(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPointerup for HtmlElement {
    type Event = PointerEvent;

    fn on_pointerup(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerup", callback)
    }
}

impl OnPointerup for MathMlElement {
    type Event = PointerEvent;

    fn on_pointerup(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerup", callback)
    }
}

impl OnPointerup for SvgElement {
    type Event = PointerEvent;

    fn on_pointerup(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerup", callback)
    }
}

/// Listening to `popstate` events.
pub trait OnPopstate {
    /// The interface of the `popstate` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `popstate` event, until the listener is dropped.
    fn on_popstate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPopstate for Window {
    type Event = PopStateEvent;

    fn on_popstate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "popstate", callback)
    }
}

/// Listening to `prerenderingchange` events.
pub trait OnPrerenderingchange {
    /// The interface of the `prerenderingchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `prerenderingchange` event, until the listener is dropped.
    fn on_prerenderingchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPrerenderingchange for Document {
    type Event = Event;

    fn on_prerenderingchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "prerenderingchange", callback)
    }
}

/// Listening to `prioritychange` events.
pub trait OnPrioritychange {
    /// The interface of the `prioritychange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `prioritychange` event, until the listener is dropped.
    fn on_prioritychange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPrioritychange for TaskSignal {
    type Event = TaskPriorityChangeEvent;

    fn on_prioritychange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "prioritychange", callback)
    }
}

/// Listening to `processorerror` events.
pub trait OnProcessorerror {
    /// The interface of the `processorerror` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `processorerror` event, until the listener is dropped.
    fn on_processorerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnProcessorerror for AudioWorkletNode {
    type Event = ErrorEvent;

    fn on_processorerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "processorerror", callback)
    }
}

/// Listening to `progress` events.
pub trait OnProgress {
    /// The interface of the `progress` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `progress` event, until the listener is dropped.
    fn on_progress(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnProgress for BackgroundFetchRegistration {
    type Event = Event;

    fn on_progress(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "progress", callback)
    }
}

impl OnProgress for FileReader {
    type Event = ProgressEvent;

    fn on_progress(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "progress", callback)
    }
}

impl OnProgress for HtmlMediaElement {
    type Event = Event;

    fn on_progress(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "progress", callback)
    }
}

impl OnProgress for XmlHttpRequest {
    type Event = ProgressEvent;

    fn on_progress(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "progress", callback)
    }
}

impl OnProgress for XmlHttpRequestUpload {
    type Event = ProgressEvent;

    fn on_progress(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "progress", callback)
    }
}

/// Listening to `promptaction` events.
pub trait OnPromptaction {
    /// The interface of the `promptaction` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `promptaction` event, until the listener is dropped.
    fn on_promptaction(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPromptaction for HtmlGeolocationElement {
    type Event = Event;

    fn on_promptaction(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "promptaction", callback)
    }
}
