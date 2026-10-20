// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `disconnect` events.
pub trait OnDisconnect {
    /// The interface of the `disconnect` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `disconnect` event, until the listener is dropped.
    fn on_disconnect(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDisconnect for Hid {
    type Event = HidConnectionEvent;

    fn on_disconnect(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "disconnect", callback)
    }
}

impl OnDisconnect for RemotePlayback {
    type Event = Event;

    fn on_disconnect(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "disconnect", callback)
    }
}

impl OnDisconnect for SerialPort {
    type Event = Event;

    fn on_disconnect(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "disconnect", callback)
    }
}

impl OnDisconnect for Usb {
    type Event = UsbConnectionEvent;

    fn on_disconnect(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "disconnect", callback)
    }
}

/// Listening to `dispose` events.
pub trait OnDispose {
    /// The interface of the `dispose` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `dispose` event, until the listener is dropped.
    fn on_dispose(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDispose for NavigationHistoryEntry {
    type Event = Event;

    fn on_dispose(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dispose", callback)
    }
}

/// Listening to `DOMActivate` events.
pub trait OnDomActivate {
    /// The interface of the `DOMActivate` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `DOMActivate` event, until the listener is dropped.
    fn on_dom_activate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDomActivate for Element {
    type Event = UiEvent;

    fn on_dom_activate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "DOMActivate", callback)
    }
}

/// Listening to `DOMContentLoaded` events.
pub trait OnDomContentLoaded {
    /// The interface of the `DOMContentLoaded` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `DOMContentLoaded` event, until the listener is dropped.
    fn on_dom_content_loaded(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDomContentLoaded for Document {
    type Event = Event;

    fn on_dom_content_loaded(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "DOMContentLoaded", callback)
    }
}

/// Listening to `downloadprogress` events.
pub trait OnDownloadprogress {
    /// The interface of the `downloadprogress` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `downloadprogress` event, until the listener is dropped.
    fn on_downloadprogress(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDownloadprogress for CreateMonitor {
    type Event = ProgressEvent;

    fn on_downloadprogress(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "downloadprogress", callback)
    }
}

/// Listening to `drag` events.
pub trait OnDrag {
    /// The interface of the `drag` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `drag` event, until the listener is dropped.
    fn on_drag(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDrag for HtmlElement {
    type Event = DragEvent;

    fn on_drag(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "drag", callback)
    }
}

/// Listening to `dragend` events.
pub trait OnDragend {
    /// The interface of the `dragend` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `dragend` event, until the listener is dropped.
    fn on_dragend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDragend for HtmlElement {
    type Event = DragEvent;

    fn on_dragend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dragend", callback)
    }
}

/// Listening to `dragenter` events.
pub trait OnDragenter {
    /// The interface of the `dragenter` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `dragenter` event, until the listener is dropped.
    fn on_dragenter(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDragenter for HtmlElement {
    type Event = DragEvent;

    fn on_dragenter(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dragenter", callback)
    }
}

/// Listening to `dragleave` events.
pub trait OnDragleave {
    /// The interface of the `dragleave` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `dragleave` event, until the listener is dropped.
    fn on_dragleave(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDragleave for HtmlElement {
    type Event = DragEvent;

    fn on_dragleave(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dragleave", callback)
    }
}

/// Listening to `dragover` events.
pub trait OnDragover {
    /// The interface of the `dragover` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `dragover` event, until the listener is dropped.
    fn on_dragover(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDragover for HtmlElement {
    type Event = DragEvent;

    fn on_dragover(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dragover", callback)
    }
}
