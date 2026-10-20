// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `online` events.
pub trait OnOnline {
    /// The interface of the `online` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `online` event, until the listener is dropped.
    fn on_online(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnOnline for Window {
    type Event = Event;

    fn on_online(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "online", callback)
    }
}

impl OnOnline for WorkerGlobalScope {
    type Event = Event;

    fn on_online(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "online", callback)
    }
}

/// Listening to `open` events.
pub trait OnOpen {
    /// The interface of the `open` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `open` event, until the listener is dropped.
    fn on_open(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnOpen for EventSource {
    type Event = Event;

    fn on_open(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "open", callback)
    }
}

impl OnOpen for RtcDataChannel {
    type Event = Event;

    fn on_open(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "open", callback)
    }
}

impl OnOpen for WebSocket {
    type Event = Event;

    fn on_open(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "open", callback)
    }
}

/// Listening to `orientationchange` events.
pub trait OnOrientationchange {
    /// The interface of the `orientationchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `orientationchange` event, until the listener is dropped.
    fn on_orientationchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnOrientationchange for Window {
    type Event = Event;

    fn on_orientationchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "orientationchange", callback)
    }
}

/// Listening to `pagehide` events.
pub trait OnPagehide {
    /// The interface of the `pagehide` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `pagehide` event, until the listener is dropped.
    fn on_pagehide(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPagehide for Window {
    type Event = PageTransitionEvent;

    fn on_pagehide(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pagehide", callback)
    }
}

/// Listening to `pagereveal` events.
pub trait OnPagereveal {
    /// The interface of the `pagereveal` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `pagereveal` event, until the listener is dropped.
    fn on_pagereveal(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPagereveal for Window {
    type Event = PageRevealEvent;

    fn on_pagereveal(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pagereveal", callback)
    }
}

/// Listening to `pageshow` events.
pub trait OnPageshow {
    /// The interface of the `pageshow` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `pageshow` event, until the listener is dropped.
    fn on_pageshow(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPageshow for Window {
    type Event = PageTransitionEvent;

    fn on_pageshow(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pageshow", callback)
    }
}

/// Listening to `pageswap` events.
pub trait OnPageswap {
    /// The interface of the `pageswap` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `pageswap` event, until the listener is dropped.
    fn on_pageswap(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPageswap for Window {
    type Event = PageSwapEvent;

    fn on_pageswap(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "pageswap", callback)
    }
}

/// Listening to `paste` events.
pub trait OnPaste {
    /// The interface of the `paste` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `paste` event, until the listener is dropped.
    fn on_paste(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnPaste for HtmlElement {
    type Event = ClipboardEvent;

    fn on_paste(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "paste", callback)
    }
}

impl OnPaste for MathMlElement {
    type Event = ClipboardEvent;

    fn on_paste(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "paste", callback)
    }
}

impl OnPaste for SvgElement {
    type Event = ClipboardEvent;

    fn on_paste(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "paste", callback)
    }
}
