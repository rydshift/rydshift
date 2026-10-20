// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `error` events.
pub trait OnError {
    /// The interface of the `error` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `error` event, until the listener is dropped.
    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnError for AudioContext {
    type Event = Event;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for EventSource {
    type Event = Event;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for FileReader {
    type Event = ProgressEvent;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for HtmlCameraElement {
    type Event = DomException;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for HtmlElement {
    type Event = Event;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for HtmlMediaElement {
    type Event = Event;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for HtmlMicrophoneElement {
    type Event = DomException;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for HtmlSourceElement {
    type Event = Event;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for HtmlTrackElement {
    type Event = Event;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for HtmlUserMediaElement {
    type Event = DomException;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for IdbRequest {
    type Event = Event;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for MediaRecorder {
    type Event = ErrorEvent;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for Notification {
    type Event = Event;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for RtcDataChannel {
    type Event = RtcErrorEvent;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for RtcDtlsTransport {
    type Event = RtcErrorEvent;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for Sensor {
    type Event = SensorErrorEvent;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for ServiceWorker {
    type Event = Event;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for SharedWorker {
    type Event = Event;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for SourceBuffer {
    type Event = Event;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for SpeechRecognition {
    type Event = SpeechRecognitionErrorEvent;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for SpeechSynthesisUtterance {
    type Event = SpeechSynthesisErrorEvent;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for WebSocket {
    type Event = Event;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for Window {
    type Event = Event;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for Worker {
    type Event = Event;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for WorkerGlobalScope {
    type Event = Event;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for XmlHttpRequest {
    type Event = ProgressEvent;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}

impl OnError for XmlHttpRequestUpload {
    type Event = ProgressEvent;

    fn on_error(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "error", callback)
    }
}
