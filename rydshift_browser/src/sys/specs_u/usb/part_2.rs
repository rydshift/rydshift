// What `usb` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl UsbIsochronousInTransferPacket {
    /// `new USBIsochronousInTransferPacket(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousInTransferPacket.USBIsochronousInTransferPacket`).
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "USBIsochronousInTransferPacket", throws)
    )]
    pub fn new(
        scope: &Global,
        feature: crate::features::UsbIsochronousInTransferPacket,
        status: UsbTransferStatus,
    ) -> Result<UsbIsochronousInTransferPacket, JsError> {
        let _ = (feature, status);
        match scope.absent {}
    }

    /// `new USBIsochronousInTransferPacket(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousInTransferPacket.USBIsochronousInTransferPacket`).
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "USBIsochronousInTransferPacket", throws)
    )]
    pub fn new_with_data(
        scope: &Global,
        feature: crate::features::UsbIsochronousInTransferPacket,
        status: UsbTransferStatus,
        data: &JsValue,
    ) -> Result<UsbIsochronousInTransferPacket, JsError> {
        let _ = (feature, status, data);
        match scope.absent {}
    }

    /// `USBIsochronousInTransferPacket.data`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousInTransferPacket.data`).
    #[cfg_attr(rydshift, rydshift::host(getter = "data"))]
    pub fn data(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// `USBIsochronousInTransferPacket.status`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousInTransferPacket.status`).
    #[cfg_attr(rydshift, rydshift::host(getter = "status"))]
    pub fn status(&self) -> UsbTransferStatus {
        match self.absent {}
    }
}

/// `USBIsochronousInTransferResult`: [MDN](https://developer.mozilla.org/docs/Web/API/USBIsochronousInTransferResult).
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousInTransferResult`).
#[cfg_attr(rydshift, rydshift::host(interface = "USBIsochronousInTransferResult"))]
pub struct UsbIsochronousInTransferResult {
    pub(in crate::sys) absent: Absent,
}

impl Clone for UsbIsochronousInTransferResult {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for UsbIsochronousInTransferResult {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for UsbIsochronousInTransferResult {}

impl Handle for UsbIsochronousInTransferResult {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for UsbIsochronousInTransferResult {
    #[cfg_attr(
        rydshift,
        rydshift::host(instance_of = "USBIsochronousInTransferResult")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl UsbIsochronousInTransferResult {
    /// `new USBIsochronousInTransferResult(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousInTransferResult.USBIsochronousInTransferResult`).
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "USBIsochronousInTransferResult", throws)
    )]
    pub fn new(
        scope: &Global,
        feature: crate::features::UsbIsochronousInTransferResult,
        packets: &[UsbIsochronousInTransferPacket],
    ) -> Result<UsbIsochronousInTransferResult, JsError> {
        let _ = (feature, packets);
        match scope.absent {}
    }

    /// `new USBIsochronousInTransferResult(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousInTransferResult.USBIsochronousInTransferResult`).
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "USBIsochronousInTransferResult", throws)
    )]
    pub fn new_with_data(
        scope: &Global,
        feature: crate::features::UsbIsochronousInTransferResult,
        packets: &[UsbIsochronousInTransferPacket],
        data: &JsValue,
    ) -> Result<UsbIsochronousInTransferResult, JsError> {
        let _ = (feature, packets, data);
        match scope.absent {}
    }

    /// `USBIsochronousInTransferResult.data`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousInTransferResult.data`).
    #[cfg_attr(rydshift, rydshift::host(getter = "data"))]
    pub fn data(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// `USBIsochronousInTransferResult.packets`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousInTransferResult.packets`).
    #[cfg_attr(rydshift, rydshift::host(getter = "packets"))]
    pub fn packets(&self) -> Vec<UsbIsochronousInTransferPacket> {
        match self.absent {}
    }
}

/// `USBIsochronousOutTransferPacket`: [MDN](https://developer.mozilla.org/docs/Web/API/USBIsochronousOutTransferPacket).
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousOutTransferPacket`).
#[cfg_attr(
    rydshift,
    rydshift::host(interface = "USBIsochronousOutTransferPacket")
)]
pub struct UsbIsochronousOutTransferPacket {
    pub(in crate::sys) absent: Absent,
}

impl Clone for UsbIsochronousOutTransferPacket {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for UsbIsochronousOutTransferPacket {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for UsbIsochronousOutTransferPacket {}

impl Handle for UsbIsochronousOutTransferPacket {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for UsbIsochronousOutTransferPacket {
    #[cfg_attr(
        rydshift,
        rydshift::host(instance_of = "USBIsochronousOutTransferPacket")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
