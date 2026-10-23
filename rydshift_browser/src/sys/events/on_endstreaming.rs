// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `endstreaming` events.
pub trait OnEndstreaming {
    /// The interface of the `endstreaming` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `endstreaming` event, until the listener is dropped.
    fn on_endstreaming(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnEndstreaming for ManagedMediaSource {
    type Event = Event;

    fn on_endstreaming(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "endstreaming", callback)
    }
}

/// Listening to `enter` events.
pub trait OnEnter {
    /// The interface of the `enter` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `enter` event, until the listener is dropped.
    fn on_enter(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnEnter for DocumentPictureInPicture {
    type Event = DocumentPictureInPictureEvent;

    fn on_enter(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "enter", callback)
    }
}

impl OnEnter for TextTrackCue {
    type Event = Event;

    fn on_enter(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "enter", callback)
    }
}

/// Listening to `enterpictureinpicture` events.
pub trait OnEnterpictureinpicture {
    /// The interface of the `enterpictureinpicture` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `enterpictureinpicture` event, until the listener is dropped.
    fn on_enterpictureinpicture(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnEnterpictureinpicture for HtmlVideoElement {
    type Event = PictureInPictureEvent;

    fn on_enterpictureinpicture(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "enterpictureinpicture", callback)
    }
}
