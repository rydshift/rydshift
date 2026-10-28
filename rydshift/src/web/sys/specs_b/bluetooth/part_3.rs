// What `bluetooth` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl BluetoothRemoteGattCharacteristic {
    /// `BluetoothRemoteGATTCharacteristic.writeValueWithoutResponse`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.writeValueWithoutResponse`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "writeValueWithoutResponse", throws, promise)
    )]
    pub fn write_value_without_response(
        &self,
        feature: crate::web::sys::features::BluetoothRemoteGattCharacteristicWriteValueWithoutResponse,
        value: &[u8],
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `BluetoothRemoteGATTCharacteristic.startNotifications`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.startNotifications`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "startNotifications", throws, promise)
    )]
    pub fn start_notifications(
        &self,
    ) -> Promised<Result<BluetoothRemoteGattCharacteristic, JsError>> {
        match self.absent {}
    }

    /// `BluetoothRemoteGATTCharacteristic.stopNotifications`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.stopNotifications`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "stopNotifications", throws, promise)
    )]
    pub fn stop_notifications(
        &self,
    ) -> Promised<Result<BluetoothRemoteGattCharacteristic, JsError>> {
        match self.absent {}
    }

    /// `BluetoothRemoteGATTCharacteristic.oncharacteristicvaluechanged`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.characteristicvaluechanged_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oncharacteristicvaluechanged"))]
    pub fn oncharacteristicvaluechanged(&self) -> JsValue {
        match self.absent {}
    }

    /// `BluetoothRemoteGATTCharacteristic.oncharacteristicvaluechanged`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.characteristicvaluechanged_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oncharacteristicvaluechanged"))]
    pub fn set_oncharacteristicvaluechanged(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `BluetoothCharacteristicProperties`: [MDN](https://developer.mozilla.org/docs/Web/API/BluetoothCharacteristicProperties).
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothCharacteristicProperties`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "BluetoothCharacteristicProperties")
)]
pub struct BluetoothCharacteristicProperties {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for BluetoothCharacteristicProperties {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BluetoothCharacteristicProperties {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BluetoothCharacteristicProperties {}

impl Handle for BluetoothCharacteristicProperties {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BluetoothCharacteristicProperties {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "BluetoothCharacteristicProperties")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl BluetoothCharacteristicProperties {
    /// `BluetoothCharacteristicProperties.broadcast`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothCharacteristicProperties.broadcast`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "broadcast"))]
    pub fn broadcast(&self) -> bool {
        match self.absent {}
    }

    /// `BluetoothCharacteristicProperties.read`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothCharacteristicProperties.read`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "read"))]
    pub fn read(&self) -> bool {
        match self.absent {}
    }

    /// `BluetoothCharacteristicProperties.writeWithoutResponse`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothCharacteristicProperties.writeWithoutResponse`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "writeWithoutResponse"))]
    pub fn write_without_response(&self) -> bool {
        match self.absent {}
    }

    /// `BluetoothCharacteristicProperties.write`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothCharacteristicProperties.write`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "write"))]
    pub fn write(&self) -> bool {
        match self.absent {}
    }

    /// `BluetoothCharacteristicProperties.notify`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothCharacteristicProperties.notify`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "notify"))]
    pub fn notify(&self) -> bool {
        match self.absent {}
    }

    /// `BluetoothCharacteristicProperties.indicate`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothCharacteristicProperties.indicate`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "indicate"))]
    pub fn indicate(&self) -> bool {
        match self.absent {}
    }

    /// `BluetoothCharacteristicProperties.authenticatedSignedWrites`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothCharacteristicProperties.authenticatedSignedWrites`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "authenticatedSignedWrites"))]
    pub fn authenticated_signed_writes(&self) -> bool {
        match self.absent {}
    }

    /// `BluetoothCharacteristicProperties.reliableWrite`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothCharacteristicProperties.reliableWrite`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "reliableWrite"))]
    pub fn reliable_write(&self) -> bool {
        match self.absent {}
    }

    /// `BluetoothCharacteristicProperties.writableAuxiliaries`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothCharacteristicProperties.writableAuxiliaries`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "writableAuxiliaries"))]
    pub fn writable_auxiliaries(&self) -> bool {
        match self.absent {}
    }
}
