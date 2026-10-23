// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `change` events.
pub trait OnChange {
    /// The interface of the `change` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `change` event, until the listener is dropped.
    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnChange for AudioTrackList {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for CookieStore {
    type Event = CookieChangeEvent;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for DevicePosture {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for HtmlInputElement {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for HtmlSelectElement {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for IdleDetector {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for MediaQueryList {
    type Event = MediaQueryListEvent;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for NetworkInformation {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for PermissionStatus {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for PresentationAvailability {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for ScreenOrientation {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for TextTrackList {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

impl OnChange for VideoTrackList {
    type Event = Event;

    fn on_change(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "change", callback)
    }
}

/// Listening to `characterboundsupdate` events.
pub trait OnCharacterboundsupdate {
    /// The interface of the `characterboundsupdate` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `characterboundsupdate` event, until the listener is dropped.
    fn on_characterboundsupdate(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnCharacterboundsupdate for EditContext {
    type Event = CharacterBoundsUpdateEvent;

    fn on_characterboundsupdate(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "characterboundsupdate", callback)
    }
}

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
