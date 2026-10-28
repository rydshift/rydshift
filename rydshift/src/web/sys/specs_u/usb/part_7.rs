// What `usb` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl UsbAlternateInterface {
    /// `new USBAlternateInterface(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBAlternateInterface.USBAlternateInterface`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "USBAlternateInterface", throws)
    )]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::UsbAlternateInterface,
        device_interface: &UsbInterface,
        alternate_setting: u8,
    ) -> Result<UsbAlternateInterface, UsbAlternateInterfaceConstructorError> {
        let _ = (feature, device_interface, alternate_setting);
        match scope.absent {}
    }

    /// `USBAlternateInterface.alternateSetting`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBAlternateInterface.alternateSetting`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "alternateSetting"))]
    pub fn alternate_setting(&self) -> u8 {
        match self.absent {}
    }

    /// `USBAlternateInterface.interfaceClass`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBAlternateInterface.interfaceClass`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "interfaceClass"))]
    pub fn interface_class(&self) -> u8 {
        match self.absent {}
    }

    /// `USBAlternateInterface.interfaceSubclass`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBAlternateInterface.interfaceSubclass`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "interfaceSubclass"))]
    pub fn interface_subclass(&self) -> u8 {
        match self.absent {}
    }

    /// `USBAlternateInterface.interfaceProtocol`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBAlternateInterface.interfaceProtocol`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "interfaceProtocol"))]
    pub fn interface_protocol(&self) -> u8 {
        match self.absent {}
    }

    /// `USBAlternateInterface.interfaceName`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBAlternateInterface.interfaceName`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "interfaceName"))]
    pub fn interface_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `USBAlternateInterface.endpoints`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBAlternateInterface.endpoints`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "endpoints"))]
    pub fn endpoints(&self) -> Vec<UsbEndpoint> {
        match self.absent {}
    }
}

/// `USBEndpoint`: [MDN](https://developer.mozilla.org/docs/Web/API/USBEndpoint).
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBEndpoint`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "USBEndpoint"))]
pub struct UsbEndpoint {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for UsbEndpoint {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for UsbEndpoint {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for UsbEndpoint {}

impl Handle for UsbEndpoint {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for UsbEndpoint {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "USBEndpoint"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl UsbEndpoint {
    /// `new USBEndpoint(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBEndpoint.USBEndpoint`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "USBEndpoint", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::UsbEndpoint,
        alternate: &UsbAlternateInterface,
        endpoint_number: u8,
        direction: UsbDirection,
    ) -> Result<UsbEndpoint, JsError> {
        let _ = (feature, alternate, endpoint_number, direction);
        match scope.absent {}
    }

    /// `USBEndpoint.endpointNumber`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBEndpoint.endpointNumber`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "endpointNumber"))]
    pub fn endpoint_number(&self) -> u8 {
        match self.absent {}
    }

    /// `USBEndpoint.direction`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBEndpoint.direction`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "direction"))]
    pub fn direction(&self) -> UsbDirection {
        match self.absent {}
    }

    /// `USBEndpoint.type`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBEndpoint.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> UsbEndpointType {
        match self.absent {}
    }

    /// `USBEndpoint.packetSize`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBEndpoint.packetSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "packetSize"))]
    pub fn packet_size(&self) -> u32 {
        match self.absent {}
    }
}

/// The dictionary `USBDeviceRequestOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct UsbDeviceRequestOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "filters"))]
    pub filters: Vec<UsbDeviceFilter>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "exclusionFilters"))]
    pub exclusion_filters: Option<
        crate::web::host::Detected<
            crate::web::sys::features::UsbDeviceRequestOptionsExclusionFilters,
            Vec<UsbDeviceFilter>,
        >,
    >,
}

/// The dictionary `USBConnectionEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct UsbConnectionEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "device"))]
    pub device: UsbDevice,
}

/// The enumeration `USBTransferStatus`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UsbTransferStatus {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "ok"))]
    Ok,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "stall"))]
    Stall,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "babble"))]
    Babble,
}
