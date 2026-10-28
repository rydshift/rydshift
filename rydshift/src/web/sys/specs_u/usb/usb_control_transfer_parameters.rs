// What `usb` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `USBControlTransferParameters`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct UsbControlTransferParameters {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "requestType"))]
    pub request_type: UsbRequestType,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "recipient"))]
    pub recipient: UsbRecipient,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "request"))]
    pub request: u8,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "value"))]
    pub value: u16,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "index"))]
    pub index: u16,
}

/// The enumeration `USBDirection`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UsbDirection {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "in"))]
    In,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "out"))]
    Out,
}

/// The enumeration `USBEndpointType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UsbEndpointType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bulk"))]
    Bulk,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "interrupt"))]
    Interrupt,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "isochronous"))]
    Isochronous,
}

/// The dictionary `USBDeviceFilter`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct UsbDeviceFilter {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "vendorId"))]
    pub vendor_id: Option<u16>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "productId"))]
    pub product_id: Option<u16>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "classCode"))]
    pub class_code: Option<u8>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "subclassCode"))]
    pub subclass_code: Option<u8>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "protocolCode"))]
    pub protocol_code: Option<u8>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "serialNumber"))]
    pub serial_number: Option<String>,
}

/// The enumeration `USBRequestType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UsbRequestType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "standard"))]
    Standard,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "class"))]
    Class,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "vendor"))]
    Vendor,
}

/// The enumeration `USBRecipient`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UsbRecipient {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "device"))]
    Device,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "interface"))]
    Interface,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "endpoint"))]
    Endpoint,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "other"))]
    Other,
}
