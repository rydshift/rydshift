// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `BluetoothRemoteGATTCharacteristic.writeValueWithResponse`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.writeValueWithResponse`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BluetoothRemoteGattCharacteristicWriteValueWithResponse {
    _detected: (),
}

impl BluetoothRemoteGattCharacteristicWriteValueWithResponse {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_member = "BluetoothRemoteGATTCharacteristic.writeValueWithResponse"
        )
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothRemoteGATTCharacteristic.writeValueWithoutResponse`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTCharacteristic.writeValueWithoutResponse`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BluetoothRemoteGattCharacteristicWriteValueWithoutResponse {
    _detected: (),
}

impl BluetoothRemoteGattCharacteristicWriteValueWithoutResponse {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_member = "BluetoothRemoteGATTCharacteristic.writeValueWithoutResponse"
        )
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothCharacteristicProperties`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothCharacteristicProperties`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BluetoothCharacteristicProperties {
    _detected: (),
}

impl BluetoothCharacteristicProperties {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "BluetoothCharacteristicProperties")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothRemoteGATTDescriptor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothRemoteGATTDescriptor`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BluetoothRemoteGattDescriptor {
    _detected: (),
}

impl BluetoothRemoteGattDescriptor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "BluetoothRemoteGATTDescriptor")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BluetoothUUID`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BluetoothUUID`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BluetoothUuid {
    _detected: (),
}

impl BluetoothUuid {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "BluetoothUUID"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ClipboardChangeEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ClipboardChangeEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ClipboardChangeEvent {
    _detected: (),
}

impl ClipboardChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "ClipboardChangeEvent"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ClipboardItem`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ClipboardItem`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ClipboardItem {
    _detected: (),
}

impl ClipboardItem {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "ClipboardItem"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ClipboardItem.presentationStyle`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.ClipboardItem.presentationStyle`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ClipboardItemPresentationStyle {
    _detected: (),
}

impl ClipboardItemPresentationStyle {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ClipboardItem.presentationStyle")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ClipboardItem.supports`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ClipboardItem.supports_static`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ClipboardItemSupports {
    _detected: (),
}

impl ClipboardItemSupports {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_static = "ClipboardItem.supports"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Clipboard.read`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Clipboard.read`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ClipboardRead {
    _detected: (),
}

impl ClipboardRead {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Clipboard.read"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Clipboard.readText`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Clipboard.readText`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ClipboardReadText {
    _detected: (),
}

impl ClipboardReadText {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Clipboard.readText"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
