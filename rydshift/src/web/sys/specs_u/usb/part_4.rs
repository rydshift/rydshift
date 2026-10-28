// What `usb` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl UsbDevice {
    /// `USBDevice.usbVersionMajor`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.usbVersionMajor`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "usbVersionMajor"))]
    pub fn usb_version_major(&self) -> u8 {
        match self.absent {}
    }

    /// `USBDevice.usbVersionMinor`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.usbVersionMinor`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "usbVersionMinor"))]
    pub fn usb_version_minor(&self) -> u8 {
        match self.absent {}
    }

    /// `USBDevice.usbVersionSubminor`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.usbVersionSubminor`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "usbVersionSubminor"))]
    pub fn usb_version_subminor(&self) -> u8 {
        match self.absent {}
    }

    /// `USBDevice.deviceClass`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.deviceClass`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "deviceClass"))]
    pub fn device_class(&self) -> u8 {
        match self.absent {}
    }

    /// `USBDevice.deviceSubclass`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.deviceSubclass`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "deviceSubclass"))]
    pub fn device_subclass(&self) -> u8 {
        match self.absent {}
    }

    /// `USBDevice.deviceProtocol`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.deviceProtocol`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "deviceProtocol"))]
    pub fn device_protocol(&self) -> u8 {
        match self.absent {}
    }

    /// `USBDevice.vendorId`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.vendorId`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "vendorId"))]
    pub fn vendor_id(&self) -> u16 {
        match self.absent {}
    }

    /// `USBDevice.productId`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.productId`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "productId"))]
    pub fn product_id(&self) -> u16 {
        match self.absent {}
    }

    /// `USBDevice.deviceVersionMajor`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.deviceVersionMajor`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "deviceVersionMajor"))]
    pub fn device_version_major(&self) -> u8 {
        match self.absent {}
    }

    /// `USBDevice.deviceVersionMinor`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.deviceVersionMinor`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "deviceVersionMinor"))]
    pub fn device_version_minor(&self) -> u8 {
        match self.absent {}
    }
}

impl UsbDevice {
    /// `USBDevice.deviceVersionSubminor`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.deviceVersionSubminor`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "deviceVersionSubminor"))]
    pub fn device_version_subminor(&self) -> u8 {
        match self.absent {}
    }

    /// `USBDevice.manufacturerName`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.manufacturerName`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "manufacturerName"))]
    pub fn manufacturer_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `USBDevice.productName`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.productName`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "productName"))]
    pub fn product_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `USBDevice.serialNumber`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.serialNumber`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "serialNumber"))]
    pub fn serial_number(&self) -> Option<String> {
        match self.absent {}
    }

    /// `USBDevice.configuration`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.configuration`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "configuration"))]
    pub fn configuration(&self) -> Option<UsbConfiguration> {
        match self.absent {}
    }

    /// `USBDevice.configurations`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.configurations`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "configurations"))]
    pub fn configurations(&self) -> Vec<UsbConfiguration> {
        match self.absent {}
    }

    /// `USBDevice.opened`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.opened`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "opened"))]
    pub fn opened(&self) -> bool {
        match self.absent {}
    }

    /// `USBDevice.open`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.open`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "open", throws, promise))]
    pub fn open(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `USBDevice.close`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.close`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close", throws, promise))]
    pub fn close(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `USBDevice.forget`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.forget`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "forget", promise))]
    pub fn forget(&self, feature: crate::web::sys::features::UsbDeviceForget) -> Promised<()> {
        let _ = feature;
        match self.absent {}
    }
}
