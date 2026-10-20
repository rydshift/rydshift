// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `beforexrselect` events.
pub trait OnBeforexrselect {
    /// The interface of the `beforexrselect` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `beforexrselect` event, until the listener is dropped.
    fn on_beforexrselect(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnBeforexrselect for HtmlElement {
    type Event = XrSessionEvent;

    fn on_beforexrselect(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "beforexrselect", callback)
    }
}

impl OnBeforexrselect for MathMlElement {
    type Event = XrSessionEvent;

    fn on_beforexrselect(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "beforexrselect", callback)
    }
}

impl OnBeforexrselect for SvgElement {
    type Event = XrSessionEvent;

    fn on_beforexrselect(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "beforexrselect", callback)
    }
}

/// Listening to `blocked` events.
pub trait OnBlocked {
    /// The interface of the `blocked` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `blocked` event, until the listener is dropped.
    fn on_blocked(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnBlocked for IdbOpenDbRequest {
    type Event = IdbVersionChangeEvent;

    fn on_blocked(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "blocked", callback)
    }
}

/// Listening to `blur` events.
pub trait OnBlur {
    /// The interface of the `blur` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `blur` event, until the listener is dropped.
    fn on_blur(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnBlur for Element {
    type Event = FocusEvent;

    fn on_blur(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "blur", callback)
    }
}

impl OnBlur for HtmlElement {
    type Event = Event;

    fn on_blur(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "blur", callback)
    }
}

impl OnBlur for Window {
    type Event = Event;

    fn on_blur(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "blur", callback)
    }
}

/// Listening to `boundary` events.
pub trait OnBoundary {
    /// The interface of the `boundary` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `boundary` event, until the listener is dropped.
    fn on_boundary(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnBoundary for SpeechSynthesisUtterance {
    type Event = SpeechSynthesisEvent;

    fn on_boundary(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "boundary", callback)
    }
}

/// Listening to `bufferedamountlow` events.
pub trait OnBufferedamountlow {
    /// The interface of the `bufferedamountlow` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `bufferedamountlow` event, until the listener is dropped.
    fn on_bufferedamountlow(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnBufferedamountlow for RtcDataChannel {
    type Event = Event;

    fn on_bufferedamountlow(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "bufferedamountlow", callback)
    }
}

/// Listening to `bufferedchange` events.
pub trait OnBufferedchange {
    /// The interface of the `bufferedchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `bufferedchange` event, until the listener is dropped.
    fn on_bufferedchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnBufferedchange for ManagedSourceBuffer {
    type Event = BufferedChangeEvent;

    fn on_bufferedchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "bufferedchange", callback)
    }
}

/// Listening to `cancel` events.
pub trait OnCancel {
    /// The interface of the `cancel` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `cancel` event, until the listener is dropped.
    fn on_cancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnCancel for Animation {
    type Event = AnimationPlaybackEvent;

    fn on_cancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "cancel", callback)
    }
}

impl OnCancel for CloseWatcher {
    type Event = Event;

    fn on_cancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "cancel", callback)
    }
}

impl OnCancel for HtmlCameraElement {
    type Event = DomException;

    fn on_cancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "cancel", callback)
    }
}

impl OnCancel for HtmlDialogElement {
    type Event = Event;

    fn on_cancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "cancel", callback)
    }
}

impl OnCancel for HtmlInputElement {
    type Event = Event;

    fn on_cancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "cancel", callback)
    }
}

impl OnCancel for HtmlMicrophoneElement {
    type Event = DomException;

    fn on_cancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "cancel", callback)
    }
}

impl OnCancel for HtmlUserMediaElement {
    type Event = DomException;

    fn on_cancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "cancel", callback)
    }
}
