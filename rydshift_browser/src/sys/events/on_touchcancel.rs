// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `touchcancel` events.
pub trait OnTouchcancel {
    /// The interface of the `touchcancel` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `touchcancel` event, until the listener is dropped.
    fn on_touchcancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnTouchcancel for Element {
    type Event = TouchEvent;

    fn on_touchcancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "touchcancel", callback)
    }
}

/// Listening to `touchend` events.
pub trait OnTouchend {
    /// The interface of the `touchend` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `touchend` event, until the listener is dropped.
    fn on_touchend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnTouchend for Element {
    type Event = TouchEvent;

    fn on_touchend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "touchend", callback)
    }
}

/// Listening to `touchmove` events.
pub trait OnTouchmove {
    /// The interface of the `touchmove` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `touchmove` event, until the listener is dropped.
    fn on_touchmove(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnTouchmove for Element {
    type Event = TouchEvent;

    fn on_touchmove(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "touchmove", callback)
    }
}

/// Listening to `touchstart` events.
pub trait OnTouchstart {
    /// The interface of the `touchstart` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `touchstart` event, until the listener is dropped.
    fn on_touchstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnTouchstart for Element {
    type Event = TouchEvent;

    fn on_touchstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "touchstart", callback)
    }
}

/// Listening to `track` events.
pub trait OnTrack {
    /// The interface of the `track` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `track` event, until the listener is dropped.
    fn on_track(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnTrack for HtmlCameraElement {
    type Event = Event;

    fn on_track(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "track", callback)
    }
}

impl OnTrack for HtmlMicrophoneElement {
    type Event = Event;

    fn on_track(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "track", callback)
    }
}

impl OnTrack for RtcPeerConnection {
    type Event = RtcTrackEvent;

    fn on_track(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "track", callback)
    }
}

/// Listening to `transitioncancel` events.
pub trait OnTransitioncancel {
    /// The interface of the `transitioncancel` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `transitioncancel` event, until the listener is dropped.
    fn on_transitioncancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnTransitioncancel for HtmlElement {
    type Event = TransitionEvent;

    fn on_transitioncancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "transitioncancel", callback)
    }
}

impl OnTransitioncancel for MathMlElement {
    type Event = TransitionEvent;

    fn on_transitioncancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "transitioncancel", callback)
    }
}

impl OnTransitioncancel for SvgElement {
    type Event = TransitionEvent;

    fn on_transitioncancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "transitioncancel", callback)
    }
}

/// Listening to `transitionend` events.
pub trait OnTransitionend {
    /// The interface of the `transitionend` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `transitionend` event, until the listener is dropped.
    fn on_transitionend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnTransitionend for HtmlElement {
    type Event = TransitionEvent;

    fn on_transitionend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "transitionend", callback)
    }
}

impl OnTransitionend for MathMlElement {
    type Event = TransitionEvent;

    fn on_transitionend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "transitionend", callback)
    }
}

impl OnTransitionend for SvgElement {
    type Event = TransitionEvent;

    fn on_transitionend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "transitionend", callback)
    }
}

/// Listening to `transitionrun` events.
pub trait OnTransitionrun {
    /// The interface of the `transitionrun` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `transitionrun` event, until the listener is dropped.
    fn on_transitionrun(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnTransitionrun for HtmlElement {
    type Event = TransitionEvent;

    fn on_transitionrun(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "transitionrun", callback)
    }
}

impl OnTransitionrun for MathMlElement {
    type Event = TransitionEvent;

    fn on_transitionrun(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "transitionrun", callback)
    }
}

impl OnTransitionrun for SvgElement {
    type Event = TransitionEvent;

    fn on_transitionrun(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "transitionrun", callback)
    }
}
