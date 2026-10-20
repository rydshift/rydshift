// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `gamepaddisconnected` events.
pub trait OnGamepaddisconnected {
    /// The interface of the `gamepaddisconnected` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `gamepaddisconnected` event, until the listener is dropped.
    fn on_gamepaddisconnected(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnGamepaddisconnected for Window {
    type Event = GamepadEvent;

    fn on_gamepaddisconnected(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "gamepaddisconnected", callback)
    }
}

/// Listening to `gatheringstatechange` events.
pub trait OnGatheringstatechange {
    /// The interface of the `gatheringstatechange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `gatheringstatechange` event, until the listener is dropped.
    fn on_gatheringstatechange(&self, callback: impl FnMut(Self::Event) + 'static)
    -> EventListener;
}

impl OnGatheringstatechange for RtcIceTransport {
    type Event = Event;

    fn on_gatheringstatechange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "gatheringstatechange", callback)
    }
}

/// Listening to `gattserverdisconnected` events.
pub trait OnGattserverdisconnected {
    /// The interface of the `gattserverdisconnected` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `gattserverdisconnected` event, until the listener is dropped.
    fn on_gattserverdisconnected(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnGattserverdisconnected for BluetoothDevice {
    type Event = Event;

    fn on_gattserverdisconnected(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "gattserverdisconnected", callback)
    }
}

/// Listening to `geometrychange` events.
pub trait OnGeometrychange {
    /// The interface of the `geometrychange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `geometrychange` event, until the listener is dropped.
    fn on_geometrychange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnGeometrychange for VirtualKeyboard {
    type Event = Event;

    fn on_geometrychange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "geometrychange", callback)
    }
}

impl OnGeometrychange for WindowControlsOverlay {
    type Event = WindowControlsOverlayGeometryChangeEvent;

    fn on_geometrychange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "geometrychange", callback)
    }
}

/// Listening to `gotpointercapture` events.
pub trait OnGotpointercapture {
    /// The interface of the `gotpointercapture` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `gotpointercapture` event, until the listener is dropped.
    fn on_gotpointercapture(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnGotpointercapture for HtmlElement {
    type Event = PointerEvent;

    fn on_gotpointercapture(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "gotpointercapture", callback)
    }
}

impl OnGotpointercapture for MathMlElement {
    type Event = PointerEvent;

    fn on_gotpointercapture(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "gotpointercapture", callback)
    }
}

impl OnGotpointercapture for SvgElement {
    type Event = PointerEvent;

    fn on_gotpointercapture(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "gotpointercapture", callback)
    }
}

/// Listening to `hashchange` events.
pub trait OnHashchange {
    /// The interface of the `hashchange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `hashchange` event, until the listener is dropped.
    fn on_hashchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnHashchange for Window {
    type Event = HashChangeEvent;

    fn on_hashchange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "hashchange", callback)
    }
}

/// Listening to `icecandidate` events.
pub trait OnIcecandidate {
    /// The interface of the `icecandidate` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `icecandidate` event, until the listener is dropped.
    fn on_icecandidate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnIcecandidate for RtcPeerConnection {
    type Event = RtcPeerConnectionIceEvent;

    fn on_icecandidate(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "icecandidate", callback)
    }
}

/// Listening to `icecandidateerror` events.
pub trait OnIcecandidateerror {
    /// The interface of the `icecandidateerror` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `icecandidateerror` event, until the listener is dropped.
    fn on_icecandidateerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnIcecandidateerror for RtcPeerConnection {
    type Event = RtcPeerConnectionIceErrorEvent;

    fn on_icecandidateerror(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "icecandidateerror", callback)
    }
}

/// Listening to `iceconnectionstatechange` events.
pub trait OnIceconnectionstatechange {
    /// The interface of the `iceconnectionstatechange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `iceconnectionstatechange` event, until the listener is dropped.
    fn on_iceconnectionstatechange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnIceconnectionstatechange for RtcPeerConnection {
    type Event = Event;

    fn on_iceconnectionstatechange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "iceconnectionstatechange", callback)
    }
}
