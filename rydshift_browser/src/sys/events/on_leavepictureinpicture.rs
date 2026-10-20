// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `leavepictureinpicture` events.
pub trait OnLeavepictureinpicture {
    /// The interface of the `leavepictureinpicture` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `leavepictureinpicture` event, until the listener is dropped.
    fn on_leavepictureinpicture(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnLeavepictureinpicture for HtmlVideoElement {
    type Event = PictureInPictureEvent;

    fn on_leavepictureinpicture(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "leavepictureinpicture", callback)
    }
}

/// Listening to `levelchange` events.
pub trait OnLevelchange {
    /// The interface of the `levelchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `levelchange` event, until the listener is dropped.
    fn on_levelchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnLevelchange for BatteryManager {
    type Event = Event;

    fn on_levelchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "levelchange", callback)
    }
}

/// Listening to `load` events.
pub trait OnLoad {
    /// The interface of the `load` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `load` event, until the listener is dropped.
    fn on_load(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnLoad for FileReader {
    type Event = ProgressEvent;

    fn on_load(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "load", callback)
    }
}

impl OnLoad for HtmlElement {
    type Event = Event;

    fn on_load(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "load", callback)
    }
}

impl OnLoad for HtmlTrackElement {
    type Event = Event;

    fn on_load(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "load", callback)
    }
}

impl OnLoad for Window {
    type Event = Event;

    fn on_load(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "load", callback)
    }
}

impl OnLoad for XmlHttpRequest {
    type Event = ProgressEvent;

    fn on_load(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "load", callback)
    }
}

impl OnLoad for XmlHttpRequestUpload {
    type Event = ProgressEvent;

    fn on_load(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "load", callback)
    }
}

/// Listening to `loadeddata` events.
pub trait OnLoadeddata {
    /// The interface of the `loadeddata` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `loadeddata` event, until the listener is dropped.
    fn on_loadeddata(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnLoadeddata for HtmlMediaElement {
    type Event = Event;

    fn on_loadeddata(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "loadeddata", callback)
    }
}

/// Listening to `loadedmetadata` events.
pub trait OnLoadedmetadata {
    /// The interface of the `loadedmetadata` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `loadedmetadata` event, until the listener is dropped.
    fn on_loadedmetadata(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnLoadedmetadata for HtmlMediaElement {
    type Event = Event;

    fn on_loadedmetadata(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "loadedmetadata", callback)
    }
}

/// Listening to `loadend` events.
pub trait OnLoadend {
    /// The interface of the `loadend` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `loadend` event, until the listener is dropped.
    fn on_loadend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnLoadend for FileReader {
    type Event = ProgressEvent;

    fn on_loadend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "loadend", callback)
    }
}

impl OnLoadend for XmlHttpRequest {
    type Event = ProgressEvent;

    fn on_loadend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "loadend", callback)
    }
}

impl OnLoadend for XmlHttpRequestUpload {
    type Event = ProgressEvent;

    fn on_loadend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "loadend", callback)
    }
}

/// Listening to `loading` events.
pub trait OnLoading {
    /// The interface of the `loading` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `loading` event, until the listener is dropped.
    fn on_loading(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnLoading for FontFaceSet {
    type Event = FontFaceSetLoadEvent;

    fn on_loading(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "loading", callback)
    }
}

/// Listening to `loadingdone` events.
pub trait OnLoadingdone {
    /// The interface of the `loadingdone` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `loadingdone` event, until the listener is dropped.
    fn on_loadingdone(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnLoadingdone for FontFaceSet {
    type Event = FontFaceSetLoadEvent;

    fn on_loadingdone(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "loadingdone", callback)
    }
}
