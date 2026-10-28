// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `loadingerror` events.
pub trait OnLoadingerror {
    /// The interface of the `loadingerror` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `loadingerror` event, until the listener is dropped.
    fn on_loadingerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnLoadingerror for FontFaceSet {
    type Event = FontFaceSetLoadEvent;

    fn on_loadingerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "loadingerror", callback)
    }
}

/// Listening to `loadstart` events.
pub trait OnLoadstart {
    /// The interface of the `loadstart` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `loadstart` event, until the listener is dropped.
    fn on_loadstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnLoadstart for FileReader {
    type Event = ProgressEvent;

    fn on_loadstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "loadstart", callback)
    }
}

impl OnLoadstart for HtmlMediaElement {
    type Event = Event;

    fn on_loadstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "loadstart", callback)
    }
}

impl OnLoadstart for XmlHttpRequest {
    type Event = ProgressEvent;

    fn on_loadstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "loadstart", callback)
    }
}

impl OnLoadstart for XmlHttpRequestUpload {
    type Event = ProgressEvent;

    fn on_loadstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "loadstart", callback)
    }
}

/// Listening to `location` events.
pub trait OnLocation {
    /// The interface of the `location` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `location` event, until the listener is dropped.
    fn on_location(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnLocation for HtmlGeolocationElement {
    type Event = Event;

    fn on_location(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "location", callback)
    }
}

/// Listening to `lostpointercapture` events.
pub trait OnLostpointercapture {
    /// The interface of the `lostpointercapture` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `lostpointercapture` event, until the listener is dropped.
    fn on_lostpointercapture(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnLostpointercapture for HtmlElement {
    type Event = PointerEvent;

    fn on_lostpointercapture(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "lostpointercapture", callback)
    }
}

impl OnLostpointercapture for MathMlElement {
    type Event = PointerEvent;

    fn on_lostpointercapture(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "lostpointercapture", callback)
    }
}

impl OnLostpointercapture for SvgElement {
    type Event = PointerEvent;

    fn on_lostpointercapture(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "lostpointercapture", callback)
    }
}

/// Listening to `managedconfigurationchange` events.
pub trait OnManagedconfigurationchange {
    /// The interface of the `managedconfigurationchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `managedconfigurationchange` event, until the listener is dropped.
    fn on_managedconfigurationchange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnManagedconfigurationchange for NavigatorManagedData {
    type Event = Event;

    fn on_managedconfigurationchange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "managedconfigurationchange", callback)
    }
}

/// Listening to `mark` events.
pub trait OnMark {
    /// The interface of the `mark` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `mark` event, until the listener is dropped.
    fn on_mark(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnMark for SpeechSynthesisUtterance {
    type Event = SpeechSynthesisEvent;

    fn on_mark(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mark", callback)
    }
}
