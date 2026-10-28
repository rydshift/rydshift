// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `auxclick` events.
pub trait OnAuxclick {
    /// The interface of the `auxclick` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `auxclick` event, until the listener is dropped.
    fn on_auxclick(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnAuxclick for HtmlElement {
    type Event = MouseEvent;

    fn on_auxclick(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "auxclick", callback)
    }
}

impl OnAuxclick for MathMlElement {
    type Event = MouseEvent;

    fn on_auxclick(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "auxclick", callback)
    }
}

impl OnAuxclick for SvgElement {
    type Event = MouseEvent;

    fn on_auxclick(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "auxclick", callback)
    }
}

/// Listening to `backgroundfetchabort` events.
pub trait OnBackgroundfetchabort {
    /// The interface of the `backgroundfetchabort` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `backgroundfetchabort` event, until the listener is dropped.
    fn on_backgroundfetchabort(&self, callback: impl FnMut(Self::Event) + 'static)
    -> EventListener;
}

impl OnBackgroundfetchabort for ServiceWorkerGlobalScope {
    type Event = BackgroundFetchEvent;

    fn on_backgroundfetchabort(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "backgroundfetchabort", callback)
    }
}

/// Listening to `backgroundfetchclick` events.
pub trait OnBackgroundfetchclick {
    /// The interface of the `backgroundfetchclick` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `backgroundfetchclick` event, until the listener is dropped.
    fn on_backgroundfetchclick(&self, callback: impl FnMut(Self::Event) + 'static)
    -> EventListener;
}

impl OnBackgroundfetchclick for ServiceWorkerGlobalScope {
    type Event = BackgroundFetchEvent;

    fn on_backgroundfetchclick(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "backgroundfetchclick", callback)
    }
}

/// Listening to `backgroundfetchfail` events.
pub trait OnBackgroundfetchfail {
    /// The interface of the `backgroundfetchfail` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `backgroundfetchfail` event, until the listener is dropped.
    fn on_backgroundfetchfail(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnBackgroundfetchfail for ServiceWorkerGlobalScope {
    type Event = BackgroundFetchUpdateUiEvent;

    fn on_backgroundfetchfail(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "backgroundfetchfail", callback)
    }
}

/// Listening to `backgroundfetchsuccess` events.
pub trait OnBackgroundfetchsuccess {
    /// The interface of the `backgroundfetchsuccess` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `backgroundfetchsuccess` event, until the listener is dropped.
    fn on_backgroundfetchsuccess(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnBackgroundfetchsuccess for ServiceWorkerGlobalScope {
    type Event = BackgroundFetchUpdateUiEvent;

    fn on_backgroundfetchsuccess(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "backgroundfetchsuccess", callback)
    }
}

/// Listening to `beforeinput` events.
pub trait OnBeforeinput {
    /// The interface of the `beforeinput` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `beforeinput` event, until the listener is dropped.
    fn on_beforeinput(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnBeforeinput for Element {
    type Event = InputEvent;

    fn on_beforeinput(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "beforeinput", callback)
    }
}

/// Listening to `beforeinstallprompt` events.
pub trait OnBeforeinstallprompt {
    /// The interface of the `beforeinstallprompt` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `beforeinstallprompt` event, until the listener is dropped.
    fn on_beforeinstallprompt(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnBeforeinstallprompt for Window {
    type Event = BeforeInstallPromptEvent;

    fn on_beforeinstallprompt(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "beforeinstallprompt", callback)
    }
}

/// Listening to `beforematch` events.
pub trait OnBeforematch {
    /// The interface of the `beforematch` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `beforematch` event, until the listener is dropped.
    fn on_beforematch(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnBeforematch for HtmlElement {
    type Event = Event;

    fn on_beforematch(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "beforematch", callback)
    }
}

/// Listening to `beforeprint` events.
pub trait OnBeforeprint {
    /// The interface of the `beforeprint` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `beforeprint` event, until the listener is dropped.
    fn on_beforeprint(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnBeforeprint for Window {
    type Event = Event;

    fn on_beforeprint(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "beforeprint", callback)
    }
}

/// Listening to `beforetoggle` events.
pub trait OnBeforetoggle {
    /// The interface of the `beforetoggle` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `beforetoggle` event, until the listener is dropped.
    fn on_beforetoggle(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnBeforetoggle for HtmlElement {
    type Event = ToggleEvent;

    fn on_beforetoggle(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "beforetoggle", callback)
    }
}
