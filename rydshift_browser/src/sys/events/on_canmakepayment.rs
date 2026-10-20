// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `canmakepayment` events.
pub trait OnCanmakepayment {
    /// The interface of the `canmakepayment` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `canmakepayment` event, until the listener is dropped.
    fn on_canmakepayment(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnCanmakepayment for ServiceWorkerGlobalScope {
    type Event = CanMakePaymentEvent;

    fn on_canmakepayment(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "canmakepayment", callback)
    }
}

/// Listening to `canplay` events.
pub trait OnCanplay {
    /// The interface of the `canplay` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `canplay` event, until the listener is dropped.
    fn on_canplay(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnCanplay for HtmlMediaElement {
    type Event = Event;

    fn on_canplay(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "canplay", callback)
    }
}

/// Listening to `canplaythrough` events.
pub trait OnCanplaythrough {
    /// The interface of the `canplaythrough` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `canplaythrough` event, until the listener is dropped.
    fn on_canplaythrough(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnCanplaythrough for HtmlMediaElement {
    type Event = Event;

    fn on_canplaythrough(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "canplaythrough", callback)
    }
}

/// Listening to `capturehandlechange` events.
pub trait OnCapturehandlechange {
    /// The interface of the `capturehandlechange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `capturehandlechange` event, until the listener is dropped.
    fn on_capturehandlechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnCapturehandlechange for MediaStreamTrack {
    type Event = Event;

    fn on_capturehandlechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "capturehandlechange", callback)
    }
}

/// Listening to `change` events.
pub trait OnChange {
    /// The interface of the `change` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `change` event, until the listener is dropped.
    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnChange for AudioTrackList {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for CookieStore {
    type Event = CookieChangeEvent;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for DevicePosture {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for HtmlInputElement {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for HtmlSelectElement {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for IdleDetector {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for MediaQueryList {
    type Event = MediaQueryListEvent;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for NetworkInformation {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for PermissionStatus {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for PresentationAvailability {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for ScreenOrientation {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for TextTrackList {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for VideoTrackList {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

/// Listening to `characterboundsupdate` events.
pub trait OnCharacterboundsupdate {
    /// The interface of the `characterboundsupdate` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `characterboundsupdate` event, until the listener is dropped.
    fn on_characterboundsupdate(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnCharacterboundsupdate for EditContext {
    type Event = CharacterBoundsUpdateEvent;

    fn on_characterboundsupdate(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "characterboundsupdate", callback)
    }
}
