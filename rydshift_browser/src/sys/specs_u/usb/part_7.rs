// What `usb` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl UsbAlternateInterface {
    /// `new USBAlternateInterface(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBAlternateInterface.USBAlternateInterface`).
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "USBAlternateInterface", throws)
    )]
    pub fn new(
        scope: &Global,
        feature: crate::features::UsbAlternateInterface,
        device_interface: &UsbInterface,
        alternate_setting: u8,
    ) -> Result<UsbAlternateInterface, UsbAlternateInterfaceConstructorError> {
        let _ = (feature, device_interface, alternate_setting);
        match scope.absent {}
    }

    /// `USBAlternateInterface.alternateSetting`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBAlternateInterface.alternateSetting`).
    #[cfg_attr(rydshift, rydshift::host(getter = "alternateSetting"))]
    pub fn alternate_setting(&self) -> u8 {
        match self.absent {}
    }

    /// `USBAlternateInterface.interfaceClass`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBAlternateInterface.interfaceClass`).
    #[cfg_attr(rydshift, rydshift::host(getter = "interfaceClass"))]
    pub fn interface_class(&self) -> u8 {
        match self.absent {}
    }

    /// `USBAlternateInterface.interfaceSubclass`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBAlternateInterface.interfaceSubclass`).
    #[cfg_attr(rydshift, rydshift::host(getter = "interfaceSubclass"))]
    pub fn interface_subclass(&self) -> u8 {
        match self.absent {}
    }

    /// `USBAlternateInterface.interfaceProtocol`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBAlternateInterface.interfaceProtocol`).
    #[cfg_attr(rydshift, rydshift::host(getter = "interfaceProtocol"))]
    pub fn interface_protocol(&self) -> u8 {
        match self.absent {}
    }

    /// `USBAlternateInterface.interfaceName`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBAlternateInterface.interfaceName`).
    #[cfg_attr(rydshift, rydshift::host(getter = "interfaceName"))]
    pub fn interface_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `USBAlternateInterface.endpoints`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBAlternateInterface.endpoints`).
    #[cfg_attr(rydshift, rydshift::host(getter = "endpoints"))]
    pub fn endpoints(&self) -> Vec<UsbEndpoint> {
        match self.absent {}
    }
}

/// `USBEndpoint`: [MDN](https://developer.mozilla.org/docs/Web/API/USBEndpoint).
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBEndpoint`).
#[cfg_attr(rydshift, rydshift::host(interface = "USBEndpoint"))]
pub struct UsbEndpoint {
    pub(in crate::sys) absent: Absent,
}

impl Clone for UsbEndpoint {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for UsbEndpoint {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for UsbEndpoint {}

impl Handle for UsbEndpoint {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for UsbEndpoint {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "USBEndpoint"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl UsbEndpoint {
    /// `new USBEndpoint(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBEndpoint.USBEndpoint`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "USBEndpoint", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::features::UsbEndpoint,
        alternate: &UsbAlternateInterface,
        endpoint_number: u8,
        direction: UsbDirection,
    ) -> Result<UsbEndpoint, JsError> {
        let _ = (feature, alternate, endpoint_number, direction);
        match scope.absent {}
    }

    /// `USBEndpoint.endpointNumber`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBEndpoint.endpointNumber`).
    #[cfg_attr(rydshift, rydshift::host(getter = "endpointNumber"))]
    pub fn endpoint_number(&self) -> u8 {
        match self.absent {}
    }

    /// `USBEndpoint.direction`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBEndpoint.direction`).
    #[cfg_attr(rydshift, rydshift::host(getter = "direction"))]
    pub fn direction(&self) -> UsbDirection {
        match self.absent {}
    }

    /// `USBEndpoint.type`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBEndpoint.type`).
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> UsbEndpointType {
        match self.absent {}
    }

    /// `USBEndpoint.packetSize`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBEndpoint.packetSize`).
    #[cfg_attr(rydshift, rydshift::host(getter = "packetSize"))]
    pub fn packet_size(&self) -> u32 {
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.usb`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.usb`).
    #[cfg_attr(rydshift, rydshift::host(getter = "usb"))]
    pub fn usb(&self, feature: crate::features::NavigatorUsb) -> Usb {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `USBDeviceRequestOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct UsbDeviceRequestOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "filters"))]
    pub filters: Vec<UsbDeviceFilter>,
    #[cfg_attr(rydshift, rydshift::host(member = "exclusionFilters"))]
    pub exclusion_filters: Option<
        crate::Detected<
            crate::features::UsbDeviceRequestOptionsExclusionFilters,
            Vec<UsbDeviceFilter>,
        >,
    >,
}

/// The dictionary `USBConnectionEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct UsbConnectionEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "device"))]
    pub device: UsbDevice,
}

/// The enumeration `USBTransferStatus`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UsbTransferStatus {
    #[cfg_attr(rydshift, rydshift::host(value = "ok"))]
    Ok,
    #[cfg_attr(rydshift, rydshift::host(value = "stall"))]
    Stall,
    #[cfg_attr(rydshift, rydshift::host(value = "babble"))]
    Babble,
}
