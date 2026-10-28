// What `usb` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.usb`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.usb`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "usb"))]
    pub fn usb(&self, feature: crate::web::sys::features::NavigatorUsb) -> Usb {
        let _ = feature;
        match self.absent {}
    }
}

/// `USB`: [MDN](https://developer.mozilla.org/docs/Web/API/USB).
/// Shipped by Blink, not by every engine (browser-compat-data `api.USB`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "USB"))]
pub struct Usb {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for Usb {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for Usb {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Usb {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Usb {}

impl Handle for Usb {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Usb {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "USB"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Usb {
    /// `USB.onconnect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USB.connect_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onconnect"))]
    pub fn onconnect(&self) -> JsValue {
        match self.absent {}
    }

    /// `USB.onconnect`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USB.connect_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onconnect"))]
    pub fn set_onconnect(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `USB.ondisconnect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USB.disconnect_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ondisconnect"))]
    pub fn ondisconnect(&self) -> JsValue {
        match self.absent {}
    }

    /// `USB.ondisconnect`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USB.disconnect_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ondisconnect"))]
    pub fn set_ondisconnect(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `USB.getDevices`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USB.getDevices`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getDevices", promise))]
    pub fn get_devices(&self) -> Promised<Vec<UsbDevice>> {
        match self.absent {}
    }

    /// `USB.requestDevice`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USB.requestDevice`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "requestDevice", throws, promise)
    )]
    pub fn request_device(
        &self,
        options: &UsbDeviceRequestOptions,
    ) -> Promised<Result<UsbDevice, NotFoundError>> {
        let _ = options;
        match self.absent {}
    }
}

/// `USBConnectionEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/USBConnectionEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBConnectionEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "USBConnectionEvent"))]
pub struct UsbConnectionEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for UsbConnectionEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for UsbConnectionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for UsbConnectionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for UsbConnectionEvent {}

impl Handle for UsbConnectionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for UsbConnectionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "USBConnectionEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl UsbConnectionEvent {
    /// `new USBConnectionEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBConnectionEvent.USBConnectionEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "USBConnectionEvent", throws)
    )]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::UsbConnectionEvent,
        type_: &str,
        event_init_dict: &UsbConnectionEventInit,
    ) -> Result<UsbConnectionEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `USBConnectionEvent.device`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBConnectionEvent.device`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "device"))]
    pub fn device(&self) -> UsbDevice {
        match self.absent {}
    }
}
