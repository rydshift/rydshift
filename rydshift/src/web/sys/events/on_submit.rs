// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `submit` events.
pub trait OnSubmit {
    /// The interface of the `submit` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `submit` event, until the listener is dropped.
    fn on_submit(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnSubmit for HtmlFormElement {
    type Event = SubmitEvent;

    fn on_submit(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "submit", callback)
    }
}

/// Listening to `success` events.
pub trait OnSuccess {
    /// The interface of the `success` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `success` event, until the listener is dropped.
    fn on_success(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnSuccess for IdbOpenDbRequest {
    type Event = IdbVersionChangeEvent;

    fn on_success(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "success", callback)
    }
}

impl OnSuccess for IdbRequest {
    type Event = Event;

    fn on_success(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "success", callback)
    }
}

/// Listening to `suspend` events.
pub trait OnSuspend {
    /// The interface of the `suspend` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `suspend` event, until the listener is dropped.
    fn on_suspend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnSuspend for HtmlMediaElement {
    type Event = Event;

    fn on_suspend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "suspend", callback)
    }
}

/// Listening to `sync` events.
pub trait OnSync {
    /// The interface of the `sync` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `sync` event, until the listener is dropped.
    fn on_sync(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnSync for ServiceWorkerGlobalScope {
    type Event = SyncEvent;

    fn on_sync(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "sync", callback)
    }
}

/// Listening to `terminate` events.
pub trait OnTerminate {
    /// The interface of the `terminate` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `terminate` event, until the listener is dropped.
    fn on_terminate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnTerminate for PresentationConnection {
    type Event = Event;

    fn on_terminate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "terminate", callback)
    }
}

/// Listening to `textformatupdate` events.
pub trait OnTextformatupdate {
    /// The interface of the `textformatupdate` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `textformatupdate` event, until the listener is dropped.
    fn on_textformatupdate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnTextformatupdate for EditContext {
    type Event = TextFormatUpdateEvent;

    fn on_textformatupdate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "textformatupdate", callback)
    }
}

/// Listening to `textupdate` events.
pub trait OnTextupdate {
    /// The interface of the `textupdate` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `textupdate` event, until the listener is dropped.
    fn on_textupdate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnTextupdate for EditContext {
    type Event = TextUpdateEvent;

    fn on_textupdate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "textupdate", callback)
    }
}

/// Listening to `timeout` events.
pub trait OnTimeout {
    /// The interface of the `timeout` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `timeout` event, until the listener is dropped.
    fn on_timeout(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnTimeout for XmlHttpRequest {
    type Event = ProgressEvent;

    fn on_timeout(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "timeout", callback)
    }
}

impl OnTimeout for XmlHttpRequestUpload {
    type Event = ProgressEvent;

    fn on_timeout(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "timeout", callback)
    }
}

/// Listening to `timeupdate` events.
pub trait OnTimeupdate {
    /// The interface of the `timeupdate` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `timeupdate` event, until the listener is dropped.
    fn on_timeupdate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnTimeupdate for HtmlMediaElement {
    type Event = Event;

    fn on_timeupdate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "timeupdate", callback)
    }
}

/// Listening to `toggle` events.
pub trait OnToggle {
    /// The interface of the `toggle` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `toggle` event, until the listener is dropped.
    fn on_toggle(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnToggle for HtmlDetailsElement {
    type Event = ToggleEvent;

    fn on_toggle(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "toggle", callback)
    }
}

/// Listening to `tonechange` events.
pub trait OnTonechange {
    /// The interface of the `tonechange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `tonechange` event, until the listener is dropped.
    fn on_tonechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnTonechange for RtcdtmfSender {
    type Event = RtcdtmfToneChangeEvent;

    fn on_tonechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "tonechange", callback)
    }
}
