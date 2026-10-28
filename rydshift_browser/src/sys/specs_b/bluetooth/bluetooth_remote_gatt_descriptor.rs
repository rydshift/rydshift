// What `bluetooth` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `BluetoothRemoteGATTDescriptor`: [MDN](https://developer.mozilla.org/docs/Web/API/BluetoothRemoteGATTDescriptor).
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTDescriptor`).
#[cfg_attr(rydshift, rydshift::web(interface = "BluetoothRemoteGATTDescriptor"))]
pub struct BluetoothRemoteGattDescriptor {
    pub(in crate::sys) absent: Absent,
}

impl Clone for BluetoothRemoteGattDescriptor {
    #[cfg_attr(rydshift, rydshift::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BluetoothRemoteGattDescriptor {
    #[cfg_attr(rydshift, rydshift::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BluetoothRemoteGattDescriptor {}

impl Handle for BluetoothRemoteGattDescriptor {
    #[cfg_attr(rydshift, rydshift::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BluetoothRemoteGattDescriptor {
    #[cfg_attr(rydshift, rydshift::web(instance_of = "BluetoothRemoteGATTDescriptor"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl BluetoothRemoteGattDescriptor {
    /// `BluetoothRemoteGATTDescriptor.characteristic`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTDescriptor.characteristic`).
    #[cfg_attr(rydshift, rydshift::web(getter = "characteristic"))]
    pub fn characteristic(&self) -> BluetoothRemoteGattCharacteristic {
        match self.absent {}
    }

    /// `BluetoothRemoteGATTDescriptor.uuid`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTDescriptor.uuid`).
    #[cfg_attr(rydshift, rydshift::web(getter = "uuid"))]
    pub fn uuid(&self) -> String {
        match self.absent {}
    }

    /// `BluetoothRemoteGATTDescriptor.value`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTDescriptor.value`).
    #[cfg_attr(rydshift, rydshift::web(getter = "value"))]
    pub fn value(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// `BluetoothRemoteGATTDescriptor.readValue`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTDescriptor.readValue`).
    #[cfg_attr(rydshift, rydshift::web(method = "readValue", throws, promise))]
    pub fn read_value(&self) -> Promised<Result<Vec<u8>, JsError>> {
        match self.absent {}
    }

    /// `BluetoothRemoteGATTDescriptor.writeValue`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTDescriptor.writeValue`).
    #[cfg_attr(rydshift, rydshift::web(method = "writeValue", throws, promise))]
    pub fn write_value(&self, value: &[u8]) -> Promised<Result<(), JsError>> {
        let _ = value;
        match self.absent {}
    }
}

/// `BluetoothUUID`: [MDN](https://developer.mozilla.org/docs/Web/API/BluetoothUUID).
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothUUID`).
#[cfg_attr(rydshift, rydshift::web(interface = "BluetoothUUID"))]
pub struct BluetoothUuid {
    pub(in crate::sys) absent: Absent,
}

impl Clone for BluetoothUuid {
    #[cfg_attr(rydshift, rydshift::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BluetoothUuid {
    #[cfg_attr(rydshift, rydshift::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BluetoothUuid {}

impl Handle for BluetoothUuid {
    #[cfg_attr(rydshift, rydshift::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BluetoothUuid {
    #[cfg_attr(rydshift, rydshift::web(instance_of = "BluetoothUUID"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl BluetoothUuid {
    /// `BluetoothUUID.getService`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothUUID.getService_static`).
    #[cfg_attr(rydshift, rydshift::web(static_method = "BluetoothUUID.getService"))]
    pub fn get_service(
        scope: &Window,
        feature: crate::features::BluetoothUuid,
        name: StringOrUnsignedLong,
    ) -> String {
        let _ = (feature, name);
        match scope.absent {}
    }

    /// `BluetoothUUID.getCharacteristic`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothUUID.getCharacteristic_static`).
    #[cfg_attr(
        rydshift,
        rydshift::web(static_method = "BluetoothUUID.getCharacteristic")
    )]
    pub fn get_characteristic(
        scope: &Window,
        feature: crate::features::BluetoothUuid,
        name: StringOrUnsignedLong,
    ) -> String {
        let _ = (feature, name);
        match scope.absent {}
    }

    /// `BluetoothUUID.getDescriptor`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothUUID.getDescriptor_static`).
    #[cfg_attr(rydshift, rydshift::web(static_method = "BluetoothUUID.getDescriptor"))]
    pub fn get_descriptor(
        scope: &Window,
        feature: crate::features::BluetoothUuid,
        name: StringOrUnsignedLong,
    ) -> String {
        let _ = (feature, name);
        match scope.absent {}
    }

    /// `BluetoothUUID.canonicalUUID`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothUUID.canonicalUUID_static`).
    #[cfg_attr(rydshift, rydshift::web(static_method = "BluetoothUUID.canonicalUUID"))]
    pub fn canonical_uuid(
        scope: &Window,
        feature: crate::features::BluetoothUuid,
        alias: u32,
    ) -> String {
        let _ = (feature, alias);
        match scope.absent {}
    }
}

impl Navigator {
    /// `Navigator.bluetooth`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.bluetooth`).
    #[cfg_attr(rydshift, rydshift::web(getter = "bluetooth"))]
    pub fn bluetooth(&self, feature: crate::features::NavigatorBluetooth) -> Bluetooth {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `RequestDeviceOptions`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct RequestDeviceOptions {
    #[cfg_attr(rydshift, rydshift::web(member = "filters"))]
    pub filters: Option<Vec<BluetoothLeScanFilterInit>>,
    #[cfg_attr(rydshift, rydshift::web(member = "exclusionFilters"))]
    pub exclusion_filters: Option<
        crate::Detected<
            crate::features::RequestDeviceOptionsExclusionFilters,
            Vec<BluetoothLeScanFilterInit>,
        >,
    >,
    #[cfg_attr(rydshift, rydshift::web(member = "optionalServices"))]
    pub optional_services: Option<Vec<BluetoothServiceUuid>>,
    #[cfg_attr(rydshift, rydshift::web(member = "optionalManufacturerData"))]
    pub optional_manufacturer_data: Option<Vec<u16>>,
    #[cfg_attr(rydshift, rydshift::web(member = "acceptAllDevices"))]
    pub accept_all_devices: Option<bool>,
}
