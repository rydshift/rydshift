// What `serial` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SerialPort {
    /// `SerialPort.onconnect`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SerialPort.connect_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onconnect"))]
    pub fn onconnect(&self) -> JsValue {
        match self.absent {}
    }

    /// `SerialPort.onconnect`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SerialPort.connect_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onconnect"))]
    pub fn set_onconnect(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SerialPort.ondisconnect`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SerialPort.disconnect_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ondisconnect"))]
    pub fn ondisconnect(&self) -> JsValue {
        match self.absent {}
    }

    /// `SerialPort.ondisconnect`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SerialPort.disconnect_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ondisconnect"))]
    pub fn set_ondisconnect(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SerialPort.connected`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SerialPort.connected`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "connected"))]
    pub fn connected(&self, feature: crate::web::sys::features::SerialPortConnected) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `SerialPort.readable`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SerialPort.readable`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "readable", throws))]
    pub fn readable(&self) -> Result<Option<ReadableStream>, SerialPortReadableError> {
        match self.absent {}
    }

    /// `SerialPort.writable`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SerialPort.writable`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "writable", throws))]
    pub fn writable(&self) -> Result<Option<WritableStream>, JsError> {
        match self.absent {}
    }

    /// `SerialPort.getInfo`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SerialPort.getInfo`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getInfo"))]
    pub fn get_info(&self) -> SerialPortInfo {
        match self.absent {}
    }

    /// `SerialPort.open`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SerialPort.open`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "open", throws, promise))]
    pub fn open(&self, options: &SerialOptions) -> Promised<Result<(), JsError>> {
        let _ = options;
        match self.absent {}
    }

    /// `SerialPort.setSignals`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SerialPort.setSignals`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setSignals", throws, promise))]
    pub fn set_signals(&self) -> Promised<Result<(), SerialPortSetSignalsError>> {
        match self.absent {}
    }
}

impl SerialPort {
    /// `SerialPort.setSignals`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SerialPort.setSignals`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setSignals", throws, promise))]
    pub fn set_signals_with_signals(
        &self,
        signals: &SerialOutputSignals,
    ) -> Promised<Result<(), SerialPortSetSignalsError>> {
        let _ = signals;
        match self.absent {}
    }

    /// `SerialPort.getSignals`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SerialPort.getSignals`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getSignals", throws, promise))]
    pub fn get_signals(&self) -> Promised<Result<SerialInputSignals, JsError>> {
        match self.absent {}
    }

    /// `SerialPort.close`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SerialPort.close`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close", throws, promise))]
    pub fn close(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `SerialPort.forget`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.SerialPort.forget`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "forget", throws, promise))]
    pub fn forget(
        &self,
        feature: crate::web::sys::features::SerialPortForget,
    ) -> Promised<Result<(), JsError>> {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `SerialPortRequestOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct SerialPortRequestOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "filters"))]
    pub filters: Option<Vec<SerialPortFilter>>,
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(member = "allowedBluetoothServiceClassIds")
    )]
    pub allowed_bluetooth_service_class_ids: Option<Vec<BluetoothServiceUuid>>,
}

/// The dictionary `SerialPortInfo`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct SerialPortInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "usbVendorId"))]
    pub usb_vendor_id: Option<u16>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "usbProductId"))]
    pub usb_product_id: Option<u16>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bluetoothServiceClassId"))]
    pub bluetooth_service_class_id: Option<BluetoothServiceUuid>,
}

/// The dictionary `SerialOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct SerialOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "baudRate"))]
    pub baud_rate: u32,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "dataBits"))]
    pub data_bits: Option<u8>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "stopBits"))]
    pub stop_bits: Option<u8>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "parity"))]
    pub parity: Option<ParityType>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bufferSize"))]
    pub buffer_size: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "flowControl"))]
    pub flow_control: Option<FlowControlType>,
}

/// The dictionary `SerialOutputSignals`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct SerialOutputSignals {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "dataTerminalReady"))]
    pub data_terminal_ready: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "requestToSend"))]
    pub request_to_send: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "break"))]
    pub break_: Option<bool>,
}
