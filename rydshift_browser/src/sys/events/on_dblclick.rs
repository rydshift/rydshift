// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Listening to `dblclick` events.
pub trait OnDblclick {
    /// The interface of the `dblclick` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `dblclick` event, until the listener is dropped.
    fn on_dblclick(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDblclick for HtmlElement {
    type Event = MouseEvent;

    fn on_dblclick(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dblclick", callback)
    }
}

impl OnDblclick for MathMlElement {
    type Event = MouseEvent;

    fn on_dblclick(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dblclick", callback)
    }
}

impl OnDblclick for SvgElement {
    type Event = MouseEvent;

    fn on_dblclick(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dblclick", callback)
    }
}

/// Listening to `dequeue` events.
pub trait OnDequeue {
    /// The interface of the `dequeue` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `dequeue` event, until the listener is dropped.
    fn on_dequeue(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDequeue for AudioDecoder {
    type Event = Event;

    fn on_dequeue(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dequeue", callback)
    }
}

impl OnDequeue for AudioEncoder {
    type Event = Event;

    fn on_dequeue(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dequeue", callback)
    }
}

impl OnDequeue for VideoDecoder {
    type Event = Event;

    fn on_dequeue(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dequeue", callback)
    }
}

impl OnDequeue for VideoEncoder {
    type Event = Event;

    fn on_dequeue(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dequeue", callback)
    }
}

/// Listening to `devicechange` events.
pub trait OnDevicechange {
    /// The interface of the `devicechange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `devicechange` event, until the listener is dropped.
    fn on_devicechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDevicechange for XrSystem {
    type Event = Event;

    fn on_devicechange(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "devicechange", callback)
    }
}

/// Listening to `devicemotion` events.
pub trait OnDevicemotion {
    /// The interface of the `devicemotion` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `devicemotion` event, until the listener is dropped.
    fn on_devicemotion(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDevicemotion for Window {
    type Event = DeviceMotionEvent;

    fn on_devicemotion(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "devicemotion", callback)
    }
}

/// Listening to `deviceorientation` events.
pub trait OnDeviceorientation {
    /// The interface of the `deviceorientation` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `deviceorientation` event, until the listener is dropped.
    fn on_deviceorientation(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDeviceorientation for Window {
    type Event = DeviceOrientationEvent;

    fn on_deviceorientation(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "deviceorientation", callback)
    }
}

/// Listening to `deviceorientationabsolute` events.
pub trait OnDeviceorientationabsolute {
    /// The interface of the `deviceorientationabsolute` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `deviceorientationabsolute` event, until the listener is dropped.
    fn on_deviceorientationabsolute(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnDeviceorientationabsolute for Window {
    type Event = DeviceOrientationEvent;

    fn on_deviceorientationabsolute(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "deviceorientationabsolute", callback)
    }
}

/// Listening to `dischargingtimechange` events.
pub trait OnDischargingtimechange {
    /// The interface of the `dischargingtimechange` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `dischargingtimechange` event, until the listener is dropped.
    fn on_dischargingtimechange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener;
}

impl OnDischargingtimechange for BatteryManager {
    type Event = Event;

    fn on_dischargingtimechange(
        &self,
        callback: impl FnMut(Self::Event) + 'static,
    ) -> EventListener {
        EventListener::typed(self, "dischargingtimechange", callback)
    }
}
