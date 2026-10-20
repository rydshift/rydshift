// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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
