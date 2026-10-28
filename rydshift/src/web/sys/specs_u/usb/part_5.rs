// What `usb` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl UsbDevice {
    /// `USBDevice.selectConfiguration`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.selectConfiguration`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "selectConfiguration", throws, promise)
    )]
    pub fn select_configuration(&self, configuration_value: u8) -> Promised<Result<(), JsError>> {
        let _ = configuration_value;
        match self.absent {}
    }

    /// `USBDevice.claimInterface`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.claimInterface`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "claimInterface", throws, promise)
    )]
    pub fn claim_interface(&self, interface_number: u8) -> Promised<Result<(), JsError>> {
        let _ = interface_number;
        match self.absent {}
    }

    /// `USBDevice.releaseInterface`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.releaseInterface`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "releaseInterface", throws, promise)
    )]
    pub fn release_interface(&self, interface_number: u8) -> Promised<Result<(), JsError>> {
        let _ = interface_number;
        match self.absent {}
    }

    /// `USBDevice.selectAlternateInterface`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.selectAlternateInterface`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "selectAlternateInterface", throws, promise)
    )]
    pub fn select_alternate_interface(
        &self,
        interface_number: u8,
        alternate_setting: u8,
    ) -> Promised<Result<(), JsError>> {
        let _ = (interface_number, alternate_setting);
        match self.absent {}
    }

    /// `USBDevice.controlTransferIn`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.controlTransferIn`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "controlTransferIn", throws, promise)
    )]
    pub fn control_transfer_in(
        &self,
        setup: &UsbControlTransferParameters,
        length: u16,
    ) -> Promised<Result<UsbInTransferResult, JsError>> {
        let _ = (setup, length);
        match self.absent {}
    }

    /// `USBDevice.controlTransferOut`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.controlTransferOut`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "controlTransferOut", throws, promise)
    )]
    pub fn control_transfer_out(
        &self,
        setup: &UsbControlTransferParameters,
    ) -> Promised<Result<UsbOutTransferResult, JsError>> {
        let _ = setup;
        match self.absent {}
    }

    /// `USBDevice.controlTransferOut`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.controlTransferOut`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "controlTransferOut", throws, promise)
    )]
    pub fn control_transfer_out_with_data(
        &self,
        setup: &UsbControlTransferParameters,
        data: &[u8],
    ) -> Promised<Result<UsbOutTransferResult, JsError>> {
        let _ = (setup, data);
        match self.absent {}
    }

    /// `USBDevice.clearHalt`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.clearHalt`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clearHalt", throws, promise))]
    pub fn clear_halt(
        &self,
        direction: UsbDirection,
        endpoint_number: u8,
    ) -> Promised<Result<(), JsError>> {
        let _ = (direction, endpoint_number);
        match self.absent {}
    }

    /// `USBDevice.transferIn`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.transferIn`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "transferIn", throws, promise))]
    pub fn transfer_in(
        &self,
        endpoint_number: u8,
        length: u32,
    ) -> Promised<Result<UsbInTransferResult, JsError>> {
        let _ = (endpoint_number, length);
        match self.absent {}
    }

    /// `USBDevice.transferOut`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.transferOut`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "transferOut", throws, promise))]
    pub fn transfer_out(
        &self,
        endpoint_number: u8,
        data: &[u8],
    ) -> Promised<Result<UsbOutTransferResult, JsError>> {
        let _ = (endpoint_number, data);
        match self.absent {}
    }
}

impl UsbDevice {
    /// `USBDevice.isochronousTransferIn`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.isochronousTransferIn`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "isochronousTransferIn", throws, promise)
    )]
    pub fn isochronous_transfer_in(
        &self,
        endpoint_number: u8,
        packet_lengths: &[u32],
    ) -> Promised<Result<UsbIsochronousInTransferResult, JsError>> {
        let _ = (endpoint_number, packet_lengths);
        match self.absent {}
    }

    /// `USBDevice.isochronousTransferOut`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.isochronousTransferOut`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "isochronousTransferOut", throws, promise)
    )]
    pub fn isochronous_transfer_out(
        &self,
        endpoint_number: u8,
        data: &[u8],
        packet_lengths: &[u32],
    ) -> Promised<Result<UsbIsochronousOutTransferResult, JsError>> {
        let _ = (endpoint_number, data, packet_lengths);
        match self.absent {}
    }

    /// `USBDevice.reset`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBDevice.reset`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reset", throws, promise))]
    pub fn reset(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }
}

/// `USBConfiguration`: [MDN](https://developer.mozilla.org/docs/Web/API/USBConfiguration).
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBConfiguration`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "USBConfiguration"))]
pub struct UsbConfiguration {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for UsbConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for UsbConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for UsbConfiguration {}

impl Handle for UsbConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for UsbConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "USBConfiguration"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
