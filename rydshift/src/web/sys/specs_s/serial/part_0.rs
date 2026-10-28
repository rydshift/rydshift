// What `serial` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.serial`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Navigator.serial`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "serial"))]
    pub fn serial(&self, feature: crate::web::sys::features::NavigatorSerial) -> Serial {
        let _ = feature;
        match self.absent {}
    }
}

impl WorkerNavigator {
    /// `WorkerNavigator.serial`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.WorkerNavigator.serial`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "serial"))]
    pub fn serial(&self, feature: crate::web::sys::features::WorkerNavigatorSerial) -> Serial {
        let _ = feature;
        match self.absent {}
    }
}

/// `Serial`: [MDN](https://developer.mozilla.org/docs/Web/API/Serial).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Serial`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Serial"))]
pub struct Serial {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for Serial {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for Serial {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Serial {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Serial {}

impl Handle for Serial {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Serial {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Serial"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Serial {
    /// `Serial.getPorts`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Serial.getPorts`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getPorts", throws, promise))]
    pub fn get_ports(&self) -> Promised<Result<Vec<SerialPort>, JsError>> {
        match self.absent {}
    }

    /// `Serial.requestPort`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Serial.requestPort`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "requestPort", throws, promise))]
    pub fn request_port(&self) -> Promised<Result<SerialPort, JsError>> {
        match self.absent {}
    }

    /// `Serial.requestPort`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Serial.requestPort`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "requestPort", throws, promise))]
    pub fn request_port_with_options(
        &self,
        options: &SerialPortRequestOptions,
    ) -> Promised<Result<SerialPort, JsError>> {
        let _ = options;
        match self.absent {}
    }
}

/// `SerialPort`: [MDN](https://developer.mozilla.org/docs/Web/API/SerialPort).
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SerialPort`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SerialPort"))]
pub struct SerialPort {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for SerialPort {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for SerialPort {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SerialPort {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SerialPort {}

impl Handle for SerialPort {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SerialPort {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SerialPort"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
