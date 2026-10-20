// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `result` events.
pub trait OnResult {
    /// The interface of the `result` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `result` event, until the listener is dropped.
    fn on_result(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnResult for SpeechRecognition {
    type Event = SpeechRecognitionEvent;

    fn on_result(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "result", callback)
    }
}

/// Listening to `resume` events.
pub trait OnResume {
    /// The interface of the `resume` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `resume` event, until the listener is dropped.
    fn on_resume(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnResume for Document {
    type Event = Event;

    fn on_resume(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "resume", callback)
    }
}

impl OnResume for MediaRecorder {
    type Event = Event;

    fn on_resume(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "resume", callback)
    }
}

impl OnResume for SpeechSynthesisUtterance {
    type Event = SpeechSynthesisEvent;

    fn on_resume(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "resume", callback)
    }
}

/// Listening to `rtctransform` events.
pub trait OnRtctransform {
    /// The interface of the `rtctransform` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `rtctransform` event, until the listener is dropped.
    fn on_rtctransform(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnRtctransform for DedicatedWorkerGlobalScope {
    type Event = RtcTransformEvent;

    fn on_rtctransform(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "rtctransform", callback)
    }
}

/// Listening to `screenschange` events.
pub trait OnScreenschange {
    /// The interface of the `screenschange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `screenschange` event, until the listener is dropped.
    fn on_screenschange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnScreenschange for ScreenDetails {
    type Event = Event;

    fn on_screenschange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "screenschange", callback)
    }
}

/// Listening to `scroll` events.
pub trait OnScroll {
    /// The interface of the `scroll` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `scroll` event, until the listener is dropped.
    fn on_scroll(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnScroll for Document {
    type Event = Event;

    fn on_scroll(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "scroll", callback)
    }
}

impl OnScroll for Element {
    type Event = Event;

    fn on_scroll(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "scroll", callback)
    }
}

impl OnScroll for VisualViewport {
    type Event = Event;

    fn on_scroll(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "scroll", callback)
    }
}

/// Listening to `scrollend` events.
pub trait OnScrollend {
    /// The interface of the `scrollend` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `scrollend` event, until the listener is dropped.
    fn on_scrollend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnScrollend for Document {
    type Event = Event;

    fn on_scrollend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "scrollend", callback)
    }
}

impl OnScrollend for Element {
    type Event = Event;

    fn on_scrollend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "scrollend", callback)
    }
}

impl OnScrollend for VisualViewport {
    type Event = Event;

    fn on_scrollend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "scrollend", callback)
    }
}

/// Listening to `securitypolicyviolation` events.
pub trait OnSecuritypolicyviolation {
    /// The interface of the `securitypolicyviolation` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `securitypolicyviolation` event, until the listener is dropped.
    fn on_securitypolicyviolation(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnSecuritypolicyviolation for HtmlElement {
    type Event = SecurityPolicyViolationEvent;

    fn on_securitypolicyviolation(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "securitypolicyviolation", callback)
    }
}

impl OnSecuritypolicyviolation for MathMlElement {
    type Event = SecurityPolicyViolationEvent;

    fn on_securitypolicyviolation(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "securitypolicyviolation", callback)
    }
}

impl OnSecuritypolicyviolation for SvgElement {
    type Event = SecurityPolicyViolationEvent;

    fn on_securitypolicyviolation(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "securitypolicyviolation", callback)
    }
}

impl OnSecuritypolicyviolation for WorkerGlobalScope {
    type Event = SecurityPolicyViolationEvent;

    fn on_securitypolicyviolation(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "securitypolicyviolation", callback)
    }
}
