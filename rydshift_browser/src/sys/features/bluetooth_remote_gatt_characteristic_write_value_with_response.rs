// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `BluetoothRemoteGATTCharacteristic.writeValueWithResponse`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.writeValueWithResponse`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BluetoothRemoteGattCharacteristicWriteValueWithResponse {
    _detected: (),
}

impl BluetoothRemoteGattCharacteristicWriteValueWithResponse {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "BluetoothRemoteGATTCharacteristic.writeValueWithResponse")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothRemoteGATTCharacteristic.writeValueWithoutResponse`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.writeValueWithoutResponse`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BluetoothRemoteGattCharacteristicWriteValueWithoutResponse {
    _detected: (),
}

impl BluetoothRemoteGattCharacteristicWriteValueWithoutResponse {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_member = "BluetoothRemoteGATTCharacteristic.writeValueWithoutResponse"
        )
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothCharacteristicProperties`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothCharacteristicProperties`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BluetoothCharacteristicProperties {
    _detected: (),
}

impl BluetoothCharacteristicProperties {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "BluetoothCharacteristicProperties")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothRemoteGATTDescriptor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTDescriptor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BluetoothRemoteGattDescriptor {
    _detected: (),
}

impl BluetoothRemoteGattDescriptor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "BluetoothRemoteGATTDescriptor")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothUUID`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothUUID`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BluetoothUuid {
    _detected: (),
}

impl BluetoothUuid {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "BluetoothUUID"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ScreenOrientation.lock`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ScreenOrientation.lock`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ScreenOrientationLock {
    _detected: (),
}

impl ScreenOrientationLock {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ScreenOrientation.lock"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ScreenOrientation.unlock`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ScreenOrientation.unlock`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ScreenOrientationUnlock {
    _detected: (),
}

impl ScreenOrientationUnlock {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ScreenOrientation.unlock"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ReportingObserver`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ReportingObserver`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ReportingObserver {
    _detected: (),
}

impl ReportingObserver {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ReportingObserver"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Summarizer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Summarizer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Summarizer {
    _detected: (),
}

impl Summarizer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Summarizer"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CreateMonitor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CreateMonitor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CreateMonitor {
    _detected: (),
}

impl CreateMonitor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CreateMonitor"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `KHR_parallel_shader_compile`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.KHR_parallel_shader_compile`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct KhrParallelShaderCompile {
    _detected: (),
}

impl KhrParallelShaderCompile {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "KHR_parallel_shader_compile")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
