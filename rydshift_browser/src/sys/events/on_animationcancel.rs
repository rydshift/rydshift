// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `animationcancel` events.
pub trait OnAnimationcancel {
    /// The interface of the `animationcancel` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `animationcancel` event, until the listener is dropped.
    fn on_animationcancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnAnimationcancel for HtmlElement {
    type Event = AnimationEvent;

    fn on_animationcancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "animationcancel", callback)
    }
}

impl OnAnimationcancel for MathMlElement {
    type Event = AnimationEvent;

    fn on_animationcancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "animationcancel", callback)
    }
}

impl OnAnimationcancel for SvgElement {
    type Event = AnimationEvent;

    fn on_animationcancel(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "animationcancel", callback)
    }
}

/// Listening to `animationend` events.
pub trait OnAnimationend {
    /// The interface of the `animationend` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `animationend` event, until the listener is dropped.
    fn on_animationend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnAnimationend for HtmlElement {
    type Event = AnimationEvent;

    fn on_animationend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "animationend", callback)
    }
}

impl OnAnimationend for MathMlElement {
    type Event = AnimationEvent;

    fn on_animationend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "animationend", callback)
    }
}

impl OnAnimationend for SvgElement {
    type Event = AnimationEvent;

    fn on_animationend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "animationend", callback)
    }
}

/// Listening to `animationiteration` events.
pub trait OnAnimationiteration {
    /// The interface of the `animationiteration` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `animationiteration` event, until the listener is dropped.
    fn on_animationiteration(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnAnimationiteration for HtmlElement {
    type Event = AnimationEvent;

    fn on_animationiteration(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "animationiteration", callback)
    }
}

impl OnAnimationiteration for MathMlElement {
    type Event = AnimationEvent;

    fn on_animationiteration(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "animationiteration", callback)
    }
}

impl OnAnimationiteration for SvgElement {
    type Event = AnimationEvent;

    fn on_animationiteration(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "animationiteration", callback)
    }
}

/// Listening to `animationstart` events.
pub trait OnAnimationstart {
    /// The interface of the `animationstart` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `animationstart` event, until the listener is dropped.
    fn on_animationstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnAnimationstart for HtmlElement {
    type Event = AnimationEvent;

    fn on_animationstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "animationstart", callback)
    }
}

impl OnAnimationstart for MathMlElement {
    type Event = AnimationEvent;

    fn on_animationstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "animationstart", callback)
    }
}

impl OnAnimationstart for SvgElement {
    type Event = AnimationEvent;

    fn on_animationstart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "animationstart", callback)
    }
}

/// Listening to `appinstalled` events.
pub trait OnAppinstalled {
    /// The interface of the `appinstalled` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `appinstalled` event, until the listener is dropped.
    fn on_appinstalled(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnAppinstalled for Window {
    type Event = Event;

    fn on_appinstalled(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "appinstalled", callback)
    }
}

/// Listening to `audioend` events.
pub trait OnAudioend {
    /// The interface of the `audioend` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `audioend` event, until the listener is dropped.
    fn on_audioend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnAudioend for SpeechRecognition {
    type Event = Event;

    fn on_audioend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "audioend", callback)
    }
}

/// Listening to `audioprocess` events.
pub trait OnAudioprocess {
    /// The interface of the `audioprocess` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `audioprocess` event, until the listener is dropped.
    fn on_audioprocess(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnAudioprocess for ScriptProcessorNode {
    type Event = AudioProcessingEvent;

    fn on_audioprocess(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "audioprocess", callback)
    }
}

/// Listening to `audiostart` events.
pub trait OnAudiostart {
    /// The interface of the `audiostart` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `audiostart` event, until the listener is dropped.
    fn on_audiostart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnAudiostart for SpeechRecognition {
    type Event = Event;

    fn on_audiostart(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "audiostart", callback)
    }
}
