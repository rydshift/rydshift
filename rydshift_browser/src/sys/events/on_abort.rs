// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `abort` events.
pub trait OnAbort {
    /// The interface of the `abort` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `abort` event, until the listener is dropped.
    fn on_abort(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnAbort for AbortSignal {
    type Event = Event;

    fn on_abort(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "abort", callback)
    }
}

impl OnAbort for FileReader {
    type Event = ProgressEvent;

    fn on_abort(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "abort", callback)
    }
}

impl OnAbort for HtmlMediaElement {
    type Event = Event;

    fn on_abort(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "abort", callback)
    }
}

impl OnAbort for IdbTransaction {
    type Event = Event;

    fn on_abort(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "abort", callback)
    }
}

impl OnAbort for SourceBuffer {
    type Event = Event;

    fn on_abort(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "abort", callback)
    }
}

impl OnAbort for XmlHttpRequest {
    type Event = ProgressEvent;

    fn on_abort(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "abort", callback)
    }
}

impl OnAbort for XmlHttpRequestUpload {
    type Event = ProgressEvent;

    fn on_abort(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "abort", callback)
    }
}

/// Listening to `activate` events.
pub trait OnActivate {
    /// The interface of the `activate` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `activate` event, until the listener is dropped.
    fn on_activate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnActivate for Sensor {
    type Event = Event;

    fn on_activate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "activate", callback)
    }
}

impl OnActivate for ServiceWorkerGlobalScope {
    type Event = ExtendableEvent;

    fn on_activate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "activate", callback)
    }
}

/// Listening to `addsourcebuffer` events.
pub trait OnAddsourcebuffer {
    /// The interface of the `addsourcebuffer` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `addsourcebuffer` event, until the listener is dropped.
    fn on_addsourcebuffer(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnAddsourcebuffer for SourceBufferList {
    type Event = Event;

    fn on_addsourcebuffer(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "addsourcebuffer", callback)
    }
}

/// Listening to `addtrack` events.
pub trait OnAddtrack {
    /// The interface of the `addtrack` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `addtrack` event, until the listener is dropped.
    fn on_addtrack(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnAddtrack for AudioTrackList {
    type Event = TrackEvent;

    fn on_addtrack(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "addtrack", callback)
    }
}

impl OnAddtrack for MediaStream {
    type Event = MediaStreamTrackEvent;

    fn on_addtrack(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "addtrack", callback)
    }
}

impl OnAddtrack for TextTrackList {
    type Event = TrackEvent;

    fn on_addtrack(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "addtrack", callback)
    }
}

impl OnAddtrack for VideoTrackList {
    type Event = TrackEvent;

    fn on_addtrack(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "addtrack", callback)
    }
}

/// Listening to `afterprint` events.
pub trait OnAfterprint {
    /// The interface of the `afterprint` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `afterprint` event, until the listener is dropped.
    fn on_afterprint(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnAfterprint for Window {
    type Event = Event;

    fn on_afterprint(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "afterprint", callback)
    }
}

/// Listening to `animationcancel` events.
pub trait OnAnimationcancel {
    /// The interface of the `animationcancel` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `animationcancel` event, until the listener is dropped.
    fn on_animationcancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnAnimationcancel for HtmlElement {
    type Event = AnimationEvent;

    fn on_animationcancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "animationcancel", callback)
    }
}

impl OnAnimationcancel for MathMlElement {
    type Event = AnimationEvent;

    fn on_animationcancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "animationcancel", callback)
    }
}

impl OnAnimationcancel for SvgElement {
    type Event = AnimationEvent;

    fn on_animationcancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "animationcancel", callback)
    }
}
