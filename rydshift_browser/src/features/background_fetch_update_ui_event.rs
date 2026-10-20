//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{ScreenOrientation, Window, WorkerGlobalScope};

/// Proof that the scope has `BackgroundFetchUpdateUIEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BackgroundFetchUpdateUIEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BackgroundFetchUpdateUiEvent {
    _detected: (),
}

impl BackgroundFetchUpdateUiEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "BackgroundFetchUpdateUIEvent")
    )]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `OTPCredential`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.OTPCredential`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct OtpCredential {
    _detected: (),
}

impl OtpCredential {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "OTPCredential"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Bluetooth`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Bluetooth`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct Bluetooth {
    _detected: (),
}

impl Bluetooth {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Bluetooth"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Bluetooth.getAvailability`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Bluetooth.getAvailability`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BluetoothGetAvailability {
    _detected: (),
}

impl BluetoothGetAvailability {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Bluetooth.getAvailability"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothDevice`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothDevice`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BluetoothDevice {
    _detected: (),
}

impl BluetoothDevice {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "BluetoothDevice"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothRemoteGATTServer`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTServer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BluetoothRemoteGattServer {
    _detected: (),
}

impl BluetoothRemoteGattServer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "BluetoothRemoteGATTServer"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothRemoteGATTService`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTService`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BluetoothRemoteGattService {
    _detected: (),
}

impl BluetoothRemoteGattService {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "BluetoothRemoteGATTService"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothRemoteGATTCharacteristic`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BluetoothRemoteGattCharacteristic {
    _detected: (),
}

impl BluetoothRemoteGattCharacteristic {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "BluetoothRemoteGATTCharacteristic")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothRemoteGATTCharacteristic.getDescriptor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.getDescriptor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BluetoothRemoteGattCharacteristicGetDescriptor {
    _detected: (),
}

impl BluetoothRemoteGattCharacteristicGetDescriptor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "BluetoothRemoteGATTCharacteristic.getDescriptor")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothRemoteGATTCharacteristic.getDescriptors`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.getDescriptors`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BluetoothRemoteGattCharacteristicGetDescriptors {
    _detected: (),
}

impl BluetoothRemoteGattCharacteristicGetDescriptors {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "BluetoothRemoteGATTCharacteristic.getDescriptors")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothRemoteGATTCharacteristic.writeValueWithResponse`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.writeValueWithResponse`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BluetoothRemoteGattCharacteristicWriteValueWithResponse {
    _detected: (),
}

impl BluetoothRemoteGattCharacteristicWriteValueWithResponse {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "BluetoothRemoteGATTCharacteristic.writeValueWithResponse")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothRemoteGATTCharacteristic.writeValueWithoutResponse`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.writeValueWithoutResponse`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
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
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothCharacteristicProperties`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothCharacteristicProperties`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BluetoothCharacteristicProperties {
    _detected: (),
}

impl BluetoothCharacteristicProperties {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "BluetoothCharacteristicProperties")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothRemoteGATTDescriptor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTDescriptor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BluetoothRemoteGattDescriptor {
    _detected: (),
}

impl BluetoothRemoteGattDescriptor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "BluetoothRemoteGATTDescriptor")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothUUID`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothUUID`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BluetoothUuid {
    _detected: (),
}

impl BluetoothUuid {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "BluetoothUUID"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ScreenOrientation.lock`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ScreenOrientation.lock`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ScreenOrientationLock {
    _detected: (),
}

impl ScreenOrientationLock {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ScreenOrientation.lock"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ScreenOrientation.unlock`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ScreenOrientation.unlock`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ScreenOrientationUnlock {
    _detected: (),
}

impl ScreenOrientationUnlock {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "ScreenOrientation.unlock"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
