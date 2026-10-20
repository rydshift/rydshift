// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `characteristicvaluechanged` events.
pub trait OnCharacteristicvaluechanged {
    /// The interface of the `characteristicvaluechanged` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `characteristicvaluechanged` event, until the listener is dropped.
    fn on_characteristicvaluechanged(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnCharacteristicvaluechanged for BluetoothRemoteGattCharacteristic {
    type Event = Event;

    fn on_characteristicvaluechanged(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "characteristicvaluechanged", callback)
    }
}

/// Listening to `chargingchange` events.
pub trait OnChargingchange {
    /// The interface of the `chargingchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `chargingchange` event, until the listener is dropped.
    fn on_chargingchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnChargingchange for BatteryManager {
    type Event = Event;

    fn on_chargingchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "chargingchange", callback)
    }
}

/// Listening to `chargingtimechange` events.
pub trait OnChargingtimechange {
    /// The interface of the `chargingtimechange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `chargingtimechange` event, until the listener is dropped.
    fn on_chargingtimechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnChargingtimechange for BatteryManager {
    type Event = Event;

    fn on_chargingtimechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "chargingtimechange", callback)
    }
}

/// Listening to `click` events.
pub trait OnClick {
    /// The interface of the `click` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `click` event, until the listener is dropped.
    fn on_click(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnClick for Element {
    type Event = MouseEvent;

    fn on_click(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "click", callback)
    }
}

impl OnClick for HtmlElement {
    type Event = MouseEvent;

    fn on_click(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "click", callback)
    }
}

impl OnClick for MathMlElement {
    type Event = MouseEvent;

    fn on_click(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "click", callback)
    }
}

impl OnClick for Notification {
    type Event = Event;

    fn on_click(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "click", callback)
    }
}

impl OnClick for SvgElement {
    type Event = MouseEvent;

    fn on_click(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "click", callback)
    }
}

/// Listening to `close` events.
pub trait OnClose {
    /// The interface of the `close` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `close` event, until the listener is dropped.
    fn on_close(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnClose for CloseWatcher {
    type Event = Event;

    fn on_close(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "close", callback)
    }
}

impl OnClose for HtmlDialogElement {
    type Event = Event;

    fn on_close(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "close", callback)
    }
}

impl OnClose for IdbDatabase {
    type Event = Event;

    fn on_close(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "close", callback)
    }
}

impl OnClose for Notification {
    type Event = Event;

    fn on_close(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "close", callback)
    }
}

impl OnClose for PresentationConnection {
    type Event = PresentationConnectionCloseEvent;

    fn on_close(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "close", callback)
    }
}

impl OnClose for RtcDataChannel {
    type Event = Event;

    fn on_close(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "close", callback)
    }
}

impl OnClose for WebSocket {
    type Event = CloseEvent;

    fn on_close(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "close", callback)
    }
}

/// Listening to `closing` events.
pub trait OnClosing {
    /// The interface of the `closing` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `closing` event, until the listener is dropped.
    fn on_closing(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnClosing for RtcDataChannel {
    type Event = Event;

    fn on_closing(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "closing", callback)
    }
}

/// Listening to `command` events.
pub trait OnCommand {
    /// The interface of the `command` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `command` event, until the listener is dropped.
    fn on_command(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnCommand for HtmlElement {
    type Event = CommandEvent;

    fn on_command(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "command", callback)
    }
}
