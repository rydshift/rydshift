// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `pointerenter` events.
pub trait OnPointerenter {
    /// The interface of the `pointerenter` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `pointerenter` event, until the listener is dropped.
    fn on_pointerenter(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPointerenter for HtmlElement {
    type Event = PointerEvent;

    fn on_pointerenter(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerenter", callback)
    }
}

impl OnPointerenter for MathMlElement {
    type Event = PointerEvent;

    fn on_pointerenter(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerenter", callback)
    }
}

impl OnPointerenter for SvgElement {
    type Event = PointerEvent;

    fn on_pointerenter(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerenter", callback)
    }
}

/// Listening to `pointerleave` events.
pub trait OnPointerleave {
    /// The interface of the `pointerleave` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `pointerleave` event, until the listener is dropped.
    fn on_pointerleave(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPointerleave for HtmlElement {
    type Event = PointerEvent;

    fn on_pointerleave(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerleave", callback)
    }
}

impl OnPointerleave for MathMlElement {
    type Event = PointerEvent;

    fn on_pointerleave(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerleave", callback)
    }
}

impl OnPointerleave for SvgElement {
    type Event = PointerEvent;

    fn on_pointerleave(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerleave", callback)
    }
}

/// Listening to `pointerlockchange` events.
pub trait OnPointerlockchange {
    /// The interface of the `pointerlockchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `pointerlockchange` event, until the listener is dropped.
    fn on_pointerlockchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPointerlockchange for Document {
    type Event = Event;

    fn on_pointerlockchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerlockchange", callback)
    }
}

/// Listening to `pointerlockerror` events.
pub trait OnPointerlockerror {
    /// The interface of the `pointerlockerror` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `pointerlockerror` event, until the listener is dropped.
    fn on_pointerlockerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPointerlockerror for Document {
    type Event = Event;

    fn on_pointerlockerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerlockerror", callback)
    }
}

/// Listening to `pointermove` events.
pub trait OnPointermove {
    /// The interface of the `pointermove` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `pointermove` event, until the listener is dropped.
    fn on_pointermove(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPointermove for HtmlElement {
    type Event = PointerEvent;

    fn on_pointermove(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointermove", callback)
    }
}

impl OnPointermove for MathMlElement {
    type Event = PointerEvent;

    fn on_pointermove(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointermove", callback)
    }
}

impl OnPointermove for SvgElement {
    type Event = PointerEvent;

    fn on_pointermove(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointermove", callback)
    }
}

/// Listening to `pointerout` events.
pub trait OnPointerout {
    /// The interface of the `pointerout` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `pointerout` event, until the listener is dropped.
    fn on_pointerout(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPointerout for HtmlElement {
    type Event = PointerEvent;

    fn on_pointerout(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerout", callback)
    }
}

impl OnPointerout for MathMlElement {
    type Event = PointerEvent;

    fn on_pointerout(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerout", callback)
    }
}

impl OnPointerout for SvgElement {
    type Event = PointerEvent;

    fn on_pointerout(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerout", callback)
    }
}

/// Listening to `pointerover` events.
pub trait OnPointerover {
    /// The interface of the `pointerover` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `pointerover` event, until the listener is dropped.
    fn on_pointerover(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPointerover for HtmlElement {
    type Event = PointerEvent;

    fn on_pointerover(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerover", callback)
    }
}

impl OnPointerover for MathMlElement {
    type Event = PointerEvent;

    fn on_pointerover(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerover", callback)
    }
}

impl OnPointerover for SvgElement {
    type Event = PointerEvent;

    fn on_pointerover(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pointerover", callback)
    }
}
