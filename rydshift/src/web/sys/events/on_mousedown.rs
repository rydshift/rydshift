// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `mousedown` events.
pub trait OnMousedown {
    /// The interface of the `mousedown` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `mousedown` event, until the listener is dropped.
    fn on_mousedown(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnMousedown for HtmlElement {
    type Event = MouseEvent;

    fn on_mousedown(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mousedown", callback)
    }
}

impl OnMousedown for MathMlElement {
    type Event = MouseEvent;

    fn on_mousedown(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mousedown", callback)
    }
}

impl OnMousedown for SvgElement {
    type Event = MouseEvent;

    fn on_mousedown(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mousedown", callback)
    }
}

/// Listening to `mouseenter` events.
pub trait OnMouseenter {
    /// The interface of the `mouseenter` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `mouseenter` event, until the listener is dropped.
    fn on_mouseenter(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnMouseenter for HtmlElement {
    type Event = MouseEvent;

    fn on_mouseenter(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mouseenter", callback)
    }
}

impl OnMouseenter for MathMlElement {
    type Event = MouseEvent;

    fn on_mouseenter(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mouseenter", callback)
    }
}

impl OnMouseenter for SvgElement {
    type Event = MouseEvent;

    fn on_mouseenter(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mouseenter", callback)
    }
}

/// Listening to `mouseleave` events.
pub trait OnMouseleave {
    /// The interface of the `mouseleave` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `mouseleave` event, until the listener is dropped.
    fn on_mouseleave(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnMouseleave for HtmlElement {
    type Event = MouseEvent;

    fn on_mouseleave(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mouseleave", callback)
    }
}

impl OnMouseleave for MathMlElement {
    type Event = MouseEvent;

    fn on_mouseleave(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mouseleave", callback)
    }
}

impl OnMouseleave for SvgElement {
    type Event = MouseEvent;

    fn on_mouseleave(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mouseleave", callback)
    }
}

/// Listening to `mousemove` events.
pub trait OnMousemove {
    /// The interface of the `mousemove` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `mousemove` event, until the listener is dropped.
    fn on_mousemove(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnMousemove for HtmlElement {
    type Event = MouseEvent;

    fn on_mousemove(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mousemove", callback)
    }
}

impl OnMousemove for MathMlElement {
    type Event = MouseEvent;

    fn on_mousemove(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mousemove", callback)
    }
}

impl OnMousemove for SvgElement {
    type Event = MouseEvent;

    fn on_mousemove(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mousemove", callback)
    }
}

/// Listening to `mouseout` events.
pub trait OnMouseout {
    /// The interface of the `mouseout` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `mouseout` event, until the listener is dropped.
    fn on_mouseout(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnMouseout for HtmlElement {
    type Event = MouseEvent;

    fn on_mouseout(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mouseout", callback)
    }
}

impl OnMouseout for MathMlElement {
    type Event = MouseEvent;

    fn on_mouseout(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mouseout", callback)
    }
}

impl OnMouseout for SvgElement {
    type Event = MouseEvent;

    fn on_mouseout(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mouseout", callback)
    }
}

/// Listening to `mouseover` events.
pub trait OnMouseover {
    /// The interface of the `mouseover` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `mouseover` event, until the listener is dropped.
    fn on_mouseover(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnMouseover for HtmlElement {
    type Event = MouseEvent;

    fn on_mouseover(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mouseover", callback)
    }
}

impl OnMouseover for MathMlElement {
    type Event = MouseEvent;

    fn on_mouseover(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mouseover", callback)
    }
}

impl OnMouseover for SvgElement {
    type Event = MouseEvent;

    fn on_mouseover(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "mouseover", callback)
    }
}
