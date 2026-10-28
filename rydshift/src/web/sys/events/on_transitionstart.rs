// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `transitionstart` events.
pub trait OnTransitionstart {
    /// The interface of the `transitionstart` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `transitionstart` event, until the listener is dropped.
    fn on_transitionstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnTransitionstart for HtmlElement {
    type Event = TransitionEvent;

    fn on_transitionstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "transitionstart", callback)
    }
}

impl OnTransitionstart for MathMlElement {
    type Event = TransitionEvent;

    fn on_transitionstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "transitionstart", callback)
    }
}

impl OnTransitionstart for SvgElement {
    type Event = TransitionEvent;

    fn on_transitionstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "transitionstart", callback)
    }
}

/// Listening to `uncapturederror` events.
pub trait OnUncapturederror {
    /// The interface of the `uncapturederror` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `uncapturederror` event, until the listener is dropped.
    fn on_uncapturederror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnUncapturederror for GpuDevice {
    type Event = GpuUncapturedErrorEvent;

    fn on_uncapturederror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "uncapturederror", callback)
    }
}

/// Listening to `unhandledrejection` events.
pub trait OnUnhandledrejection {
    /// The interface of the `unhandledrejection` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `unhandledrejection` event, until the listener is dropped.
    fn on_unhandledrejection(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnUnhandledrejection for Window {
    type Event = PromiseRejectionEvent;

    fn on_unhandledrejection(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "unhandledrejection", callback)
    }
}

impl OnUnhandledrejection for WorkerGlobalScope {
    type Event = PromiseRejectionEvent;

    fn on_unhandledrejection(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "unhandledrejection", callback)
    }
}

/// Listening to `unload` events.
pub trait OnUnload {
    /// The interface of the `unload` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `unload` event, until the listener is dropped.
    fn on_unload(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnUnload for Window {
    type Event = Event;

    fn on_unload(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "unload", callback)
    }
}

/// Listening to `unmute` events.
pub trait OnUnmute {
    /// The interface of the `unmute` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `unmute` event, until the listener is dropped.
    fn on_unmute(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnUnmute for MediaStreamTrack {
    type Event = Event;

    fn on_unmute(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "unmute", callback)
    }
}

/// Listening to `update` events.
pub trait OnUpdate {
    /// The interface of the `update` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `update` event, until the listener is dropped.
    fn on_update(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnUpdate for SourceBuffer {
    type Event = Event;

    fn on_update(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "update", callback)
    }
}

/// Listening to `updateend` events.
pub trait OnUpdateend {
    /// The interface of the `updateend` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `updateend` event, until the listener is dropped.
    fn on_updateend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnUpdateend for SourceBuffer {
    type Event = Event;

    fn on_updateend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "updateend", callback)
    }
}

/// Listening to `updatefound` events.
pub trait OnUpdatefound {
    /// The interface of the `updatefound` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `updatefound` event, until the listener is dropped.
    fn on_updatefound(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnUpdatefound for ServiceWorkerRegistration {
    type Event = Event;

    fn on_updatefound(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "updatefound", callback)
    }
}

/// Listening to `updatestart` events.
pub trait OnUpdatestart {
    /// The interface of the `updatestart` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `updatestart` event, until the listener is dropped.
    fn on_updatestart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnUpdatestart for SourceBuffer {
    type Event = Event;

    fn on_updatestart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "updatestart", callback)
    }
}

/// Listening to `upgradeneeded` events.
pub trait OnUpgradeneeded {
    /// The interface of the `upgradeneeded` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `upgradeneeded` event, until the listener is dropped.
    fn on_upgradeneeded(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnUpgradeneeded for IdbOpenDbRequest {
    type Event = IdbVersionChangeEvent;

    fn on_upgradeneeded(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "upgradeneeded", callback)
    }
}
