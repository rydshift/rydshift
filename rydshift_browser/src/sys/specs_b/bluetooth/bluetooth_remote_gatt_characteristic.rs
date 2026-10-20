// What `bluetooth` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `BluetoothRemoteGATTCharacteristic`: [MDN](https://developer.mozilla.org/docs/Web/API/BluetoothRemoteGATTCharacteristic).
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic`).
#[cfg_attr(
    rydshift,
    rydshift::host(interface = "BluetoothRemoteGATTCharacteristic")
)]
pub struct BluetoothRemoteGattCharacteristic {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for BluetoothRemoteGattCharacteristic {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for BluetoothRemoteGattCharacteristic {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BluetoothRemoteGattCharacteristic {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BluetoothRemoteGattCharacteristic {}

impl Handle for BluetoothRemoteGattCharacteristic {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BluetoothRemoteGattCharacteristic {
    #[cfg_attr(
        rydshift,
        rydshift::host(instance_of = "BluetoothRemoteGATTCharacteristic")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl BluetoothRemoteGattCharacteristic {
    /// `BluetoothRemoteGATTCharacteristic.service`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.service`).
    #[cfg_attr(rydshift, rydshift::host(getter = "service"))]
    pub fn service(&self) -> BluetoothRemoteGattService {
        match self.absent {}
    }

    /// `BluetoothRemoteGATTCharacteristic.uuid`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.uuid`).
    #[cfg_attr(rydshift, rydshift::host(getter = "uuid"))]
    pub fn uuid(&self) -> String {
        match self.absent {}
    }

    /// `BluetoothRemoteGATTCharacteristic.properties`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.properties`).
    #[cfg_attr(rydshift, rydshift::host(getter = "properties"))]
    pub fn properties(&self) -> BluetoothCharacteristicProperties {
        match self.absent {}
    }

    /// `BluetoothRemoteGATTCharacteristic.value`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.value`).
    #[cfg_attr(rydshift, rydshift::host(getter = "value"))]
    pub fn value(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// `BluetoothRemoteGATTCharacteristic.getDescriptor`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.getDescriptor`).
    #[cfg_attr(rydshift, rydshift::host(method = "getDescriptor", throws, promise))]
    pub fn get_descriptor(
        &self,
        feature: crate::features::BluetoothRemoteGattCharacteristicGetDescriptor,
        descriptor: BluetoothDescriptorUuid,
    ) -> Promised<Result<BluetoothRemoteGattDescriptor, JsError>> {
        let _ = (feature, descriptor);
        match self.absent {}
    }

    /// `BluetoothRemoteGATTCharacteristic.getDescriptors`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.getDescriptors`).
    #[cfg_attr(rydshift, rydshift::host(method = "getDescriptors", throws, promise))]
    pub fn get_descriptors(
        &self,
        feature: crate::features::BluetoothRemoteGattCharacteristicGetDescriptors,
    ) -> Promised<Result<Vec<BluetoothRemoteGattDescriptor>, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `BluetoothRemoteGATTCharacteristic.getDescriptors`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.getDescriptors`).
    #[cfg_attr(rydshift, rydshift::host(method = "getDescriptors", throws, promise))]
    pub fn get_descriptors_with_descriptor(
        &self,
        feature: crate::features::BluetoothRemoteGattCharacteristicGetDescriptors,
        descriptor: BluetoothDescriptorUuid,
    ) -> Promised<Result<Vec<BluetoothRemoteGattDescriptor>, JsError>> {
        let _ = (feature, descriptor);
        match self.absent {}
    }

    /// `BluetoothRemoteGATTCharacteristic.readValue`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.readValue`).
    #[cfg_attr(rydshift, rydshift::host(method = "readValue", throws, promise))]
    pub fn read_value(&self) -> Promised<Result<Vec<u8>, JsError>> {
        match self.absent {}
    }

    /// `BluetoothRemoteGATTCharacteristic.writeValue`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.writeValue`).
    #[cfg_attr(rydshift, rydshift::host(method = "writeValue", throws, promise))]
    pub fn write_value(&self, value: &[u8]) -> Promised<Result<(), JsError>> {
        let _ = value;
        match self.absent {}
    }

    /// `BluetoothRemoteGATTCharacteristic.writeValueWithResponse`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.writeValueWithResponse`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "writeValueWithResponse", throws, promise)
    )]
    pub fn write_value_with_response(
        &self,
        feature: crate::features::BluetoothRemoteGattCharacteristicWriteValueWithResponse,
        value: &[u8],
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, value);
        match self.absent {}
    }
}
