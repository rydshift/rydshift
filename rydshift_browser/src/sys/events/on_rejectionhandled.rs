// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `rejectionhandled` events.
pub trait OnRejectionhandled {
    /// The interface of the `rejectionhandled` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `rejectionhandled` event, until the listener is dropped.
    fn on_rejectionhandled(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnRejectionhandled for Window {
    type Event = PromiseRejectionEvent;

    fn on_rejectionhandled(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "rejectionhandled", callback)
    }
}

impl OnRejectionhandled for WorkerGlobalScope {
    type Event = PromiseRejectionEvent;

    fn on_rejectionhandled(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "rejectionhandled", callback)
    }
}

/// Listening to `release` events.
pub trait OnRelease {
    /// The interface of the `release` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `release` event, until the listener is dropped.
    fn on_release(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnRelease for WakeLockSentinel {
    type Event = Event;

    fn on_release(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "release", callback)
    }
}

/// Listening to `remove` events.
pub trait OnRemove {
    /// The interface of the `remove` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `remove` event, until the listener is dropped.
    fn on_remove(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnRemove for Animation {
    type Event = AnimationPlaybackEvent;

    fn on_remove(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "remove", callback)
    }
}

/// Listening to `removesourcebuffer` events.
pub trait OnRemovesourcebuffer {
    /// The interface of the `removesourcebuffer` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `removesourcebuffer` event, until the listener is dropped.
    fn on_removesourcebuffer(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnRemovesourcebuffer for SourceBufferList {
    type Event = Event;

    fn on_removesourcebuffer(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "removesourcebuffer", callback)
    }
}

/// Listening to `removetrack` events.
pub trait OnRemovetrack {
    /// The interface of the `removetrack` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `removetrack` event, until the listener is dropped.
    fn on_removetrack(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnRemovetrack for AudioTrackList {
    type Event = TrackEvent;

    fn on_removetrack(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "removetrack", callback)
    }
}

impl OnRemovetrack for MediaStream {
    type Event = MediaStreamTrackEvent;

    fn on_removetrack(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "removetrack", callback)
    }
}

impl OnRemovetrack for TextTrackList {
    type Event = TrackEvent;

    fn on_removetrack(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "removetrack", callback)
    }
}

impl OnRemovetrack for VideoTrackList {
    type Event = TrackEvent;

    fn on_removetrack(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "removetrack", callback)
    }
}

/// Listening to `reset` events.
pub trait OnReset {
    /// The interface of the `reset` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `reset` event, until the listener is dropped.
    fn on_reset(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnReset for HtmlFormElement {
    type Event = Event;

    fn on_reset(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "reset", callback)
    }
}

impl OnReset for XrReferenceSpace {
    type Event = XrReferenceSpaceEvent;

    fn on_reset(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "reset", callback)
    }
}

/// Listening to `resize` events.
pub trait OnResize {
    /// The interface of the `resize` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `resize` event, until the listener is dropped.
    fn on_resize(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnResize for PictureInPictureWindow {
    type Event = Event;

    fn on_resize(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "resize", callback)
    }
}

impl OnResize for VisualViewport {
    type Event = Event;

    fn on_resize(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "resize", callback)
    }
}

impl OnResize for Window {
    type Event = Event;

    fn on_resize(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "resize", callback)
    }
}

/// Listening to `resourcetimingbufferfull` events.
pub trait OnResourcetimingbufferfull {
    /// The interface of the `resourcetimingbufferfull` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `resourcetimingbufferfull` event, until the listener is dropped.
    fn on_resourcetimingbufferfull(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnResourcetimingbufferfull for Performance {
    type Event = Event;

    fn on_resourcetimingbufferfull(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "resourcetimingbufferfull", callback)
    }
}
