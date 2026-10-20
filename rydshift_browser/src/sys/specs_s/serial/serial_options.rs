// What `serial` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `SerialOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct SerialOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "baudRate"))]
    pub baud_rate: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "dataBits"))]
    pub data_bits: Option<u8>,
    #[cfg_attr(rydshift, rydshift::host(member = "stopBits"))]
    pub stop_bits: Option<u8>,
    #[cfg_attr(rydshift, rydshift::host(member = "parity"))]
    pub parity: Option<ParityType>,
    #[cfg_attr(rydshift, rydshift::host(member = "bufferSize"))]
    pub buffer_size: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "flowControl"))]
    pub flow_control: Option<FlowControlType>,
}

/// The dictionary `SerialOutputSignals`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct SerialOutputSignals {
    #[cfg_attr(rydshift, rydshift::host(member = "dataTerminalReady"))]
    pub data_terminal_ready: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "requestToSend"))]
    pub request_to_send: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "break"))]
    pub break_: Option<bool>,
}

/// The dictionary `SerialInputSignals`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct SerialInputSignals {
    #[cfg_attr(rydshift, rydshift::host(member = "dataCarrierDetect"))]
    pub data_carrier_detect: bool,
    #[cfg_attr(rydshift, rydshift::host(member = "clearToSend"))]
    pub clear_to_send: bool,
    #[cfg_attr(rydshift, rydshift::host(member = "ringIndicator"))]
    pub ring_indicator: bool,
    #[cfg_attr(rydshift, rydshift::host(member = "dataSetReady"))]
    pub data_set_ready: bool,
}

/// The dictionary `SerialPortFilter`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct SerialPortFilter {
    #[cfg_attr(rydshift, rydshift::host(member = "usbVendorId"))]
    pub usb_vendor_id: Option<u16>,
    #[cfg_attr(rydshift, rydshift::host(member = "usbProductId"))]
    pub usb_product_id: Option<u16>,
    #[cfg_attr(rydshift, rydshift::host(member = "bluetoothServiceClassId"))]
    pub bluetooth_service_class_id: Option<BluetoothServiceUuid>,
}

/// The enumeration `ParityType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ParityType {
    #[cfg_attr(rydshift, rydshift::host(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift::host(value = "even"))]
    Even,
    #[cfg_attr(rydshift, rydshift::host(value = "odd"))]
    Odd,
}

/// The enumeration `FlowControlType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FlowControlType {
    #[cfg_attr(rydshift, rydshift::host(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift::host(value = "hardware"))]
    Hardware,
}
