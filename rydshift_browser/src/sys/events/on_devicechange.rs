// Listening to each event type, typed by the interface it is dispatched as.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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

/// Listening to `disconnect` events.
pub trait OnDisconnect {
    /// The interface of the `disconnect` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `disconnect` event, until the listener is dropped.
    fn on_disconnect(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDisconnect for Hid {
    type Event = HidConnectionEvent;

    fn on_disconnect(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "disconnect", callback)
    }
}

impl OnDisconnect for RemotePlayback {
    type Event = Event;

    fn on_disconnect(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "disconnect", callback)
    }
}

impl OnDisconnect for SerialPort {
    type Event = Event;

    fn on_disconnect(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "disconnect", callback)
    }
}

impl OnDisconnect for Usb {
    type Event = UsbConnectionEvent;

    fn on_disconnect(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "disconnect", callback)
    }
}

/// Listening to `dispose` events.
pub trait OnDispose {
    /// The interface of the `dispose` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `dispose` event, until the listener is dropped.
    fn on_dispose(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDispose for NavigationHistoryEntry {
    type Event = Event;

    fn on_dispose(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dispose", callback)
    }
}

/// Listening to `downloadprogress` events.
pub trait OnDownloadprogress {
    /// The interface of the `downloadprogress` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `downloadprogress` event, until the listener is dropped.
    fn on_downloadprogress(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDownloadprogress for CreateMonitor {
    type Event = ProgressEvent;

    fn on_downloadprogress(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "downloadprogress", callback)
    }
}

/// Listening to `drag` events.
pub trait OnDrag {
    /// The interface of the `drag` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `drag` event, until the listener is dropped.
    fn on_drag(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDrag for HtmlElement {
    type Event = DragEvent;

    fn on_drag(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "drag", callback)
    }
}

/// Listening to `dragend` events.
pub trait OnDragend {
    /// The interface of the `dragend` events a listener is handed.
    type Event: Interface;

    /// Calls `callback` with each `dragend` event, until the listener is dropped.
    fn on_dragend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener;
}

impl OnDragend for HtmlElement {
    type Event = DragEvent;

    fn on_dragend(&self, callback: impl FnMut(Self::Event) + 'static) -> EventListener {
        EventListener::typed(self, "dragend", callback)
    }
}
