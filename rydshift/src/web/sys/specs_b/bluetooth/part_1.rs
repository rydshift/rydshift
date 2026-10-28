// What `bluetooth` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl BluetoothRemoteGattServer {
    /// `BluetoothRemoteGATTServer.device`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTServer.device`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "device"))]
    pub fn device(&self) -> BluetoothDevice {
        match self.absent {}
    }

    /// `BluetoothRemoteGATTServer.connected`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTServer.connected`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "connected"))]
    pub fn connected(&self) -> bool {
        match self.absent {}
    }

    /// `BluetoothRemoteGATTServer.connect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTServer.connect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "connect", throws, promise))]
    pub fn connect(&self) -> Promised<Result<BluetoothRemoteGattServer, JsError>> {
        match self.absent {}
    }

    /// `BluetoothRemoteGATTServer.disconnect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTServer.disconnect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "disconnect"))]
    pub fn disconnect(&self) {
        match self.absent {}
    }

    /// `BluetoothRemoteGATTServer.getPrimaryService`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTServer.getPrimaryService`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getPrimaryService", throws, promise)
    )]
    pub fn get_primary_service(
        &self,
        service: BluetoothServiceUuid,
    ) -> Promised<Result<BluetoothRemoteGattService, JsError>> {
        let _ = service;
        match self.absent {}
    }

    /// `BluetoothRemoteGATTServer.getPrimaryServices`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTServer.getPrimaryServices`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getPrimaryServices", throws, promise)
    )]
    pub fn get_primary_services(
        &self,
    ) -> Promised<Result<Vec<BluetoothRemoteGattService>, JsError>> {
        match self.absent {}
    }

    /// `BluetoothRemoteGATTServer.getPrimaryServices`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTServer.getPrimaryServices`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getPrimaryServices", throws, promise)
    )]
    pub fn get_primary_services_with_service(
        &self,
        service: BluetoothServiceUuid,
    ) -> Promised<Result<Vec<BluetoothRemoteGattService>, JsError>> {
        let _ = service;
        match self.absent {}
    }
}

/// `BluetoothRemoteGATTService`: [MDN](https://developer.mozilla.org/docs/Web/API/BluetoothRemoteGATTService).
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTService`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "BluetoothRemoteGATTService"))]
pub struct BluetoothRemoteGattService {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for BluetoothRemoteGattService {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for BluetoothRemoteGattService {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BluetoothRemoteGattService {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BluetoothRemoteGattService {}

impl Handle for BluetoothRemoteGattService {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BluetoothRemoteGattService {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "BluetoothRemoteGATTService")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl BluetoothRemoteGattService {
    /// `BluetoothRemoteGATTService.device`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTService.device`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "device"))]
    pub fn device(&self) -> BluetoothDevice {
        match self.absent {}
    }

    /// `BluetoothRemoteGATTService.uuid`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTService.uuid`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "uuid"))]
    pub fn uuid(&self) -> String {
        match self.absent {}
    }

    /// `BluetoothRemoteGATTService.isPrimary`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTService.isPrimary`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isPrimary"))]
    pub fn is_primary(&self) -> bool {
        match self.absent {}
    }

    /// `BluetoothRemoteGATTService.getCharacteristic`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTService.getCharacteristic`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getCharacteristic", throws, promise)
    )]
    pub fn get_characteristic(
        &self,
        characteristic: BluetoothCharacteristicUuid,
    ) -> Promised<Result<BluetoothRemoteGattCharacteristic, JsError>> {
        let _ = characteristic;
        match self.absent {}
    }

    /// `BluetoothRemoteGATTService.getCharacteristics`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTService.getCharacteristics`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getCharacteristics", throws, promise)
    )]
    pub fn get_characteristics(
        &self,
    ) -> Promised<Result<Vec<BluetoothRemoteGattCharacteristic>, JsError>> {
        match self.absent {}
    }

    /// `BluetoothRemoteGATTService.getCharacteristics`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTService.getCharacteristics`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getCharacteristics", throws, promise)
    )]
    pub fn get_characteristics_with_characteristic(
        &self,
        characteristic: BluetoothCharacteristicUuid,
    ) -> Promised<Result<Vec<BluetoothRemoteGattCharacteristic>, JsError>> {
        let _ = characteristic;
        match self.absent {}
    }
}
