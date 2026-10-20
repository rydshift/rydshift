// What `bluetooth` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Bluetooth`: [MDN](https://developer.mozilla.org/docs/Web/API/Bluetooth).
/// Shipped by Blink, not by every engine (browser-compat-data `api.Bluetooth`).
#[cfg_attr(rydshift, rydshift::host(interface = "Bluetooth"))]
pub struct Bluetooth {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for Bluetooth {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for Bluetooth {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Bluetooth {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Bluetooth {}

impl Handle for Bluetooth {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Bluetooth {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Bluetooth"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Bluetooth {
    /// `Bluetooth.getAvailability`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Bluetooth.getAvailability`).
    #[cfg_attr(rydshift, rydshift::host(method = "getAvailability", promise))]
    pub fn get_availability(
        &self,
        feature: crate::features::BluetoothGetAvailability,
    ) -> Promised<bool> {
        let _ = feature;
        match self.absent {}
    }

    /// `Bluetooth.requestDevice`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Bluetooth.requestDevice`).
    #[cfg_attr(rydshift, rydshift::host(method = "requestDevice", throws, promise))]
    pub fn request_device(&self) -> Promised<Result<BluetoothDevice, JsError>> {
        match self.absent {}
    }

    /// `Bluetooth.requestDevice`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Bluetooth.requestDevice`).
    #[cfg_attr(rydshift, rydshift::host(method = "requestDevice", throws, promise))]
    pub fn request_device_with_options(
        &self,
        options: &RequestDeviceOptions,
    ) -> Promised<Result<BluetoothDevice, JsError>> {
        let _ = options;
        match self.absent {}
    }
}

/// `BluetoothDevice`: [MDN](https://developer.mozilla.org/docs/Web/API/BluetoothDevice).
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothDevice`).
#[cfg_attr(rydshift, rydshift::host(interface = "BluetoothDevice"))]
pub struct BluetoothDevice {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for BluetoothDevice {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for BluetoothDevice {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BluetoothDevice {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BluetoothDevice {}

impl Handle for BluetoothDevice {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BluetoothDevice {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "BluetoothDevice"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl BluetoothDevice {
    /// `BluetoothDevice.id`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothDevice.id`).
    #[cfg_attr(rydshift, rydshift::host(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `BluetoothDevice.name`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothDevice.name`).
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `BluetoothDevice.gatt`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothDevice.gatt`).
    #[cfg_attr(rydshift, rydshift::host(getter = "gatt"))]
    pub fn gatt(&self) -> Option<BluetoothRemoteGattServer> {
        match self.absent {}
    }

    /// `BluetoothDevice.ongattserverdisconnected`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothDevice.gattserverdisconnected_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ongattserverdisconnected"))]
    pub fn ongattserverdisconnected(&self) -> JsValue {
        match self.absent {}
    }

    /// `BluetoothDevice.ongattserverdisconnected`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothDevice.gattserverdisconnected_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ongattserverdisconnected"))]
    pub fn set_ongattserverdisconnected(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `BluetoothRemoteGATTServer`: [MDN](https://developer.mozilla.org/docs/Web/API/BluetoothRemoteGATTServer).
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTServer`).
#[cfg_attr(rydshift, rydshift::host(interface = "BluetoothRemoteGATTServer"))]
pub struct BluetoothRemoteGattServer {
    pub(in crate::sys) absent: Absent,
}

impl Clone for BluetoothRemoteGattServer {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BluetoothRemoteGattServer {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BluetoothRemoteGattServer {}

impl Handle for BluetoothRemoteGattServer {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BluetoothRemoteGattServer {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "BluetoothRemoteGATTServer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
