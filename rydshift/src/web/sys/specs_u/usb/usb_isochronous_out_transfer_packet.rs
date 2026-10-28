// What `usb` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `USBIsochronousOutTransferPacket`: [MDN](https://developer.mozilla.org/docs/Web/API/USBIsochronousOutTransferPacket).
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousOutTransferPacket`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "USBIsochronousOutTransferPacket")
)]
pub struct UsbIsochronousOutTransferPacket {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for UsbIsochronousOutTransferPacket {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for UsbIsochronousOutTransferPacket {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for UsbIsochronousOutTransferPacket {}

impl Handle for UsbIsochronousOutTransferPacket {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for UsbIsochronousOutTransferPacket {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "USBIsochronousOutTransferPacket")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl UsbIsochronousOutTransferPacket {
    /// `new USBIsochronousOutTransferPacket(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousOutTransferPacket.USBIsochronousOutTransferPacket`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "USBIsochronousOutTransferPacket", throws)
    )]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::UsbIsochronousOutTransferPacket,
        status: UsbTransferStatus,
    ) -> Result<UsbIsochronousOutTransferPacket, JsError> {
        let _ = (feature, status);
        match scope.absent {}
    }

    /// `new USBIsochronousOutTransferPacket(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousOutTransferPacket.USBIsochronousOutTransferPacket`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "USBIsochronousOutTransferPacket", throws)
    )]
    pub fn new_with_bytes_written(
        scope: &Global,
        feature: crate::web::sys::features::UsbIsochronousOutTransferPacket,
        status: UsbTransferStatus,
        bytes_written: u32,
    ) -> Result<UsbIsochronousOutTransferPacket, JsError> {
        let _ = (feature, status, bytes_written);
        match scope.absent {}
    }

    /// `USBIsochronousOutTransferPacket.bytesWritten`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousOutTransferPacket.bytesWritten`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "bytesWritten"))]
    pub fn bytes_written(&self) -> u32 {
        match self.absent {}
    }

    /// `USBIsochronousOutTransferPacket.status`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousOutTransferPacket.status`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "status"))]
    pub fn status(&self) -> UsbTransferStatus {
        match self.absent {}
    }
}

/// `USBIsochronousOutTransferResult`: [MDN](https://developer.mozilla.org/docs/Web/API/USBIsochronousOutTransferResult).
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousOutTransferResult`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "USBIsochronousOutTransferResult")
)]
pub struct UsbIsochronousOutTransferResult {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for UsbIsochronousOutTransferResult {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for UsbIsochronousOutTransferResult {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for UsbIsochronousOutTransferResult {}

impl Handle for UsbIsochronousOutTransferResult {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for UsbIsochronousOutTransferResult {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "USBIsochronousOutTransferResult")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl UsbIsochronousOutTransferResult {
    /// `new USBIsochronousOutTransferResult(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousOutTransferResult.USBIsochronousOutTransferResult`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "USBIsochronousOutTransferResult", throws)
    )]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::UsbIsochronousOutTransferResult,
        packets: &[UsbIsochronousOutTransferPacket],
    ) -> Result<UsbIsochronousOutTransferResult, JsError> {
        let _ = (feature, packets);
        match scope.absent {}
    }

    /// `USBIsochronousOutTransferResult.packets`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBIsochronousOutTransferResult.packets`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "packets"))]
    pub fn packets(&self) -> Vec<UsbIsochronousOutTransferPacket> {
        match self.absent {}
    }
}

/// `USBDevice`: [MDN](https://developer.mozilla.org/docs/Web/API/USBDevice).
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "USBDevice"))]
pub struct UsbDevice {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for UsbDevice {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for UsbDevice {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for UsbDevice {}

impl Handle for UsbDevice {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for UsbDevice {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "USBDevice"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
