// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `USBInTransferResult`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBInTransferResult`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UsbInTransferResult {
    _detected: (),
}

impl UsbInTransferResult {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "USBInTransferResult"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBOutTransferResult`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBOutTransferResult`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UsbOutTransferResult {
    _detected: (),
}

impl UsbOutTransferResult {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "USBOutTransferResult"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBIsochronousInTransferPacket`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousInTransferPacket`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UsbIsochronousInTransferPacket {
    _detected: (),
}

impl UsbIsochronousInTransferPacket {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "USBIsochronousInTransferPacket")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBIsochronousInTransferResult`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousInTransferResult`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UsbIsochronousInTransferResult {
    _detected: (),
}

impl UsbIsochronousInTransferResult {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "USBIsochronousInTransferResult")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBIsochronousOutTransferPacket`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousOutTransferPacket`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UsbIsochronousOutTransferPacket {
    _detected: (),
}

impl UsbIsochronousOutTransferPacket {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "USBIsochronousOutTransferPacket")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBIsochronousOutTransferResult`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousOutTransferResult`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UsbIsochronousOutTransferResult {
    _detected: (),
}

impl UsbIsochronousOutTransferResult {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "USBIsochronousOutTransferResult")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBDevice`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UsbDevice {
    _detected: (),
}

impl UsbDevice {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "USBDevice"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBDevice.forget`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.forget`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UsbDeviceForget {
    _detected: (),
}

impl UsbDeviceForget {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "USBDevice.forget"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBConfiguration`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBConfiguration`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UsbConfiguration {
    _detected: (),
}

impl UsbConfiguration {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "USBConfiguration"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBInterface`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBInterface`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UsbInterface {
    _detected: (),
}

impl UsbInterface {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "USBInterface"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBAlternateInterface`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBAlternateInterface`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UsbAlternateInterface {
    _detected: (),
}

impl UsbAlternateInterface {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "USBAlternateInterface"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `USBEndpoint`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBEndpoint`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UsbEndpoint {
    _detected: (),
}

impl UsbEndpoint {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "USBEndpoint"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
