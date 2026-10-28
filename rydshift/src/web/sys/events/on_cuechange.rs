// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `cuechange` events.
pub trait OnCuechange {
    /// The interface of the `cuechange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `cuechange` event, until the listener is dropped.
    fn on_cuechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnCuechange for HtmlTrackElement {
    type Event = Event;

    fn on_cuechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "cuechange", callback)
    }
}

impl OnCuechange for TextTrack {
    type Event = Event;

    fn on_cuechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "cuechange", callback)
    }
}

/// Listening to `currententrychange` events.
pub trait OnCurrententrychange {
    /// The interface of the `currententrychange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `currententrychange` event, until the listener is dropped.
    fn on_currententrychange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnCurrententrychange for Navigation {
    type Event = NavigationCurrentEntryChangeEvent;

    fn on_currententrychange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "currententrychange", callback)
    }
}

/// Listening to `currentscreenchange` events.
pub trait OnCurrentscreenchange {
    /// The interface of the `currentscreenchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `currentscreenchange` event, until the listener is dropped.
    fn on_currentscreenchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnCurrentscreenchange for ScreenDetails {
    type Event = Event;

    fn on_currentscreenchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "currentscreenchange", callback)
    }
}

/// Listening to `cut` events.
pub trait OnCut {
    /// The interface of the `cut` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `cut` event, until the listener is dropped.
    fn on_cut(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnCut for HtmlElement {
    type Event = ClipboardEvent;

    fn on_cut(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "cut", callback)
    }
}

impl OnCut for MathMlElement {
    type Event = ClipboardEvent;

    fn on_cut(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "cut", callback)
    }
}

impl OnCut for SvgElement {
    type Event = ClipboardEvent;

    fn on_cut(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "cut", callback)
    }
}

/// Listening to `dataavailable` events.
pub trait OnDataavailable {
    /// The interface of the `dataavailable` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `dataavailable` event, until the listener is dropped.
    fn on_dataavailable(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDataavailable for MediaRecorder {
    type Event = BlobEvent;

    fn on_dataavailable(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dataavailable", callback)
    }
}

/// Listening to `datachannel` events.
pub trait OnDatachannel {
    /// The interface of the `datachannel` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `datachannel` event, until the listener is dropped.
    fn on_datachannel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDatachannel for RtcPeerConnection {
    type Event = RtcDataChannelEvent;

    fn on_datachannel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "datachannel", callback)
    }
}

/// Listening to `dblclick` events.
pub trait OnDblclick {
    /// The interface of the `dblclick` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `dblclick` event, until the listener is dropped.
    fn on_dblclick(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDblclick for HtmlElement {
    type Event = MouseEvent;

    fn on_dblclick(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dblclick", callback)
    }
}

impl OnDblclick for MathMlElement {
    type Event = MouseEvent;

    fn on_dblclick(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dblclick", callback)
    }
}

impl OnDblclick for SvgElement {
    type Event = MouseEvent;

    fn on_dblclick(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dblclick", callback)
    }
}

/// Listening to `dequeue` events.
pub trait OnDequeue {
    /// The interface of the `dequeue` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `dequeue` event, until the listener is dropped.
    fn on_dequeue(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDequeue for AudioDecoder {
    type Event = Event;

    fn on_dequeue(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dequeue", callback)
    }
}

impl OnDequeue for AudioEncoder {
    type Event = Event;

    fn on_dequeue(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dequeue", callback)
    }
}

impl OnDequeue for VideoDecoder {
    type Event = Event;

    fn on_dequeue(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dequeue", callback)
    }
}

impl OnDequeue for VideoEncoder {
    type Event = Event;

    fn on_dequeue(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dequeue", callback)
    }
}
