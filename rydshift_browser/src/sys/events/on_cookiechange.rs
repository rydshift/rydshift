// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `cookiechange` events.
pub trait OnCookiechange {
    /// The interface of the `cookiechange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `cookiechange` event, until the listener is dropped.
    fn on_cookiechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnCookiechange for ServiceWorkerGlobalScope {
    type Event = ExtendableCookieChangeEvent;

    fn on_cookiechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "cookiechange", callback)
    }
}

/// Listening to `copy` events.
pub trait OnCopy {
    /// The interface of the `copy` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `copy` event, until the listener is dropped.
    fn on_copy(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnCopy for HtmlElement {
    type Event = ClipboardEvent;

    fn on_copy(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "copy", callback)
    }
}

impl OnCopy for MathMlElement {
    type Event = ClipboardEvent;

    fn on_copy(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "copy", callback)
    }
}

impl OnCopy for SvgElement {
    type Event = ClipboardEvent;

    fn on_copy(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "copy", callback)
    }
}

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
