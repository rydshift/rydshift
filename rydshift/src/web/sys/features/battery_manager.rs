// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `BatteryManager`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BatteryManager {
    _detected: (),
}

impl BatteryManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "BatteryManager"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BatteryManager.chargingTime`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager.chargingTime`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BatteryManagerChargingTime {
    _detected: (),
}

impl BatteryManagerChargingTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "BatteryManager.chargingTime")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BatteryManager.dischargingTime`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager.dischargingTime`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BatteryManagerDischargingTime {
    _detected: (),
}

impl BatteryManagerDischargingTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "BatteryManager.dischargingTime")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Bluetooth`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Bluetooth`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Bluetooth {
    _detected: (),
}

impl Bluetooth {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "Bluetooth"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Bluetooth.getAvailability`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Bluetooth.getAvailability`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BluetoothGetAvailability {
    _detected: (),
}

impl BluetoothGetAvailability {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Bluetooth.getAvailability")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothDevice`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothDevice`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BluetoothDevice {
    _detected: (),
}

impl BluetoothDevice {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "BluetoothDevice"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothRemoteGATTServer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTServer`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BluetoothRemoteGattServer {
    _detected: (),
}

impl BluetoothRemoteGattServer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "BluetoothRemoteGATTServer")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothRemoteGATTService`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTService`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BluetoothRemoteGattService {
    _detected: (),
}

impl BluetoothRemoteGattService {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "BluetoothRemoteGATTService")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothRemoteGATTCharacteristic`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BluetoothRemoteGattCharacteristic {
    _detected: (),
}

impl BluetoothRemoteGattCharacteristic {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "BluetoothRemoteGATTCharacteristic")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothRemoteGATTCharacteristic.getDescriptor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.getDescriptor`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BluetoothRemoteGattCharacteristicGetDescriptor {
    _detected: (),
}

impl BluetoothRemoteGattCharacteristicGetDescriptor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "BluetoothRemoteGATTCharacteristic.getDescriptor")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothRemoteGATTCharacteristic.getDescriptors`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.getDescriptors`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BluetoothRemoteGattCharacteristicGetDescriptors {
    _detected: (),
}

impl BluetoothRemoteGattCharacteristicGetDescriptors {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "BluetoothRemoteGATTCharacteristic.getDescriptors")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
