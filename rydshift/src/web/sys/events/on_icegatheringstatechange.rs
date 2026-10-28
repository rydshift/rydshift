// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `icegatheringstatechange` events.
pub trait OnIcegatheringstatechange {
    /// The interface of the `icegatheringstatechange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `icegatheringstatechange` event, until the listener is dropped.
    fn on_icegatheringstatechange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnIcegatheringstatechange for RtcPeerConnection {
    type Event = Event;

    fn on_icegatheringstatechange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "icegatheringstatechange", callback)
    }
}

/// Listening to `input` events.
pub trait OnInput {
    /// The interface of the `input` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `input` event, until the listener is dropped.
    fn on_input(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnInput for Element {
    type Event = InputEvent;

    fn on_input(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "input", callback)
    }
}

/// Listening to `inputreport` events.
pub trait OnInputreport {
    /// The interface of the `inputreport` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `inputreport` event, until the listener is dropped.
    fn on_inputreport(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnInputreport for HidDevice {
    type Event = HidInputReportEvent;

    fn on_inputreport(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "inputreport", callback)
    }
}

/// Listening to `inputsourceschange` events.
pub trait OnInputsourceschange {
    /// The interface of the `inputsourceschange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `inputsourceschange` event, until the listener is dropped.
    fn on_inputsourceschange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnInputsourceschange for XrSession {
    type Event = XrInputSourcesChangeEvent;

    fn on_inputsourceschange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "inputsourceschange", callback)
    }
}

/// Listening to `install` events.
pub trait OnInstall {
    /// The interface of the `install` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `install` event, until the listener is dropped.
    fn on_install(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnInstall for ServiceWorkerGlobalScope {
    type Event = InstallEvent;

    fn on_install(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "install", callback)
    }
}

/// Listening to `invalid` events.
pub trait OnInvalid {
    /// The interface of the `invalid` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `invalid` event, until the listener is dropped.
    fn on_invalid(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnInvalid for HtmlInputElement {
    type Event = Event;

    fn on_invalid(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "invalid", callback)
    }
}

/// Listening to `keydown` events.
pub trait OnKeydown {
    /// The interface of the `keydown` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `keydown` event, until the listener is dropped.
    fn on_keydown(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnKeydown for Element {
    type Event = KeyboardEvent;

    fn on_keydown(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "keydown", callback)
    }
}

/// Listening to `keypress` events.
pub trait OnKeypress {
    /// The interface of the `keypress` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `keypress` event, until the listener is dropped.
    fn on_keypress(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnKeypress for Element {
    type Event = KeyboardEvent;

    fn on_keypress(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "keypress", callback)
    }
}

/// Listening to `keystatuseschange` events.
pub trait OnKeystatuseschange {
    /// The interface of the `keystatuseschange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `keystatuseschange` event, until the listener is dropped.
    fn on_keystatuseschange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnKeystatuseschange for MediaKeySession {
    type Event = Event;

    fn on_keystatuseschange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "keystatuseschange", callback)
    }
}

/// Listening to `keyup` events.
pub trait OnKeyup {
    /// The interface of the `keyup` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `keyup` event, until the listener is dropped.
    fn on_keyup(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnKeyup for Element {
    type Event = KeyboardEvent;

    fn on_keyup(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "keyup", callback)
    }
}

/// Listening to `languagechange` events.
pub trait OnLanguagechange {
    /// The interface of the `languagechange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `languagechange` event, until the listener is dropped.
    fn on_languagechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnLanguagechange for Window {
    type Event = Event;

    fn on_languagechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "languagechange", callback)
    }
}

impl OnLanguagechange for WorkerGlobalScope {
    type Event = Event;

    fn on_languagechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "languagechange", callback)
    }
}
