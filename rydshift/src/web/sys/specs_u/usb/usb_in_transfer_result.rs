// What `usb` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `USBInTransferResult`: [MDN](https://developer.mozilla.org/docs/Web/API/USBInTransferResult).
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBInTransferResult`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "USBInTransferResult"))]
pub struct UsbInTransferResult {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for UsbInTransferResult {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for UsbInTransferResult {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for UsbInTransferResult {}

impl Handle for UsbInTransferResult {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for UsbInTransferResult {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "USBInTransferResult"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl UsbInTransferResult {
    /// `new USBInTransferResult(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBInTransferResult.USBInTransferResult`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "USBInTransferResult", throws)
    )]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::UsbInTransferResult,
        status: UsbTransferStatus,
    ) -> Result<UsbInTransferResult, JsError> {
        let _ = (feature, status);
        match scope.absent {}
    }

    /// `new USBInTransferResult(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBInTransferResult.USBInTransferResult`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "USBInTransferResult", throws)
    )]
    pub fn new_with_data(
        scope: &Global,
        feature: crate::web::sys::features::UsbInTransferResult,
        status: UsbTransferStatus,
        data: &JsValue,
    ) -> Result<UsbInTransferResult, JsError> {
        let _ = (feature, status, data);
        match scope.absent {}
    }

    /// `USBInTransferResult.data`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBInTransferResult.data`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "data"))]
    pub fn data(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// `USBInTransferResult.status`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBInTransferResult.status`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "status"))]
    pub fn status(&self) -> UsbTransferStatus {
        match self.absent {}
    }
}

/// `USBOutTransferResult`: [MDN](https://developer.mozilla.org/docs/Web/API/USBOutTransferResult).
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBOutTransferResult`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "USBOutTransferResult"))]
pub struct UsbOutTransferResult {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for UsbOutTransferResult {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for UsbOutTransferResult {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for UsbOutTransferResult {}

impl Handle for UsbOutTransferResult {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for UsbOutTransferResult {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "USBOutTransferResult"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl UsbOutTransferResult {
    /// `new USBOutTransferResult(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBOutTransferResult.USBOutTransferResult`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "USBOutTransferResult", throws)
    )]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::UsbOutTransferResult,
        status: UsbTransferStatus,
    ) -> Result<UsbOutTransferResult, JsError> {
        let _ = (feature, status);
        match scope.absent {}
    }

    /// `new USBOutTransferResult(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBOutTransferResult.USBOutTransferResult`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "USBOutTransferResult", throws)
    )]
    pub fn new_with_bytes_written(
        scope: &Global,
        feature: crate::web::sys::features::UsbOutTransferResult,
        status: UsbTransferStatus,
        bytes_written: u32,
    ) -> Result<UsbOutTransferResult, JsError> {
        let _ = (feature, status, bytes_written);
        match scope.absent {}
    }

    /// `USBOutTransferResult.bytesWritten`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBOutTransferResult.bytesWritten`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "bytesWritten"))]
    pub fn bytes_written(&self) -> u32 {
        match self.absent {}
    }

    /// `USBOutTransferResult.status`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBOutTransferResult.status`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "status"))]
    pub fn status(&self) -> UsbTransferStatus {
        match self.absent {}
    }
}
