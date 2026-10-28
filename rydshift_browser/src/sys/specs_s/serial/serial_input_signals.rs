// What `serial` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `SerialInputSignals`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct SerialInputSignals {
    #[cfg_attr(rydshift, rydshift::web(member = "dataCarrierDetect"))]
    pub data_carrier_detect: bool,
    #[cfg_attr(rydshift, rydshift::web(member = "clearToSend"))]
    pub clear_to_send: bool,
    #[cfg_attr(rydshift, rydshift::web(member = "ringIndicator"))]
    pub ring_indicator: bool,
    #[cfg_attr(rydshift, rydshift::web(member = "dataSetReady"))]
    pub data_set_ready: bool,
}

/// The dictionary `SerialPortFilter`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct SerialPortFilter {
    #[cfg_attr(rydshift, rydshift::web(member = "usbVendorId"))]
    pub usb_vendor_id: Option<u16>,
    #[cfg_attr(rydshift, rydshift::web(member = "usbProductId"))]
    pub usb_product_id: Option<u16>,
    #[cfg_attr(rydshift, rydshift::web(member = "bluetoothServiceClassId"))]
    pub bluetooth_service_class_id: Option<BluetoothServiceUuid>,
}

/// The enumeration `ParityType`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ParityType {
    #[cfg_attr(rydshift, rydshift::web(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift::web(value = "even"))]
    Even,
    #[cfg_attr(rydshift, rydshift::web(value = "odd"))]
    Odd,
}

/// The enumeration `FlowControlType`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FlowControlType {
    #[cfg_attr(rydshift, rydshift::web(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift::web(value = "hardware"))]
    Hardware,
}
