// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `RequestInfo` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum RequestInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Request"))]
    Request(Request),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
}

impl From<Request> for RequestInfo {
    fn from(value: Request) -> Self {
        RequestInfo::Request(value)
    }
}

impl From<String> for RequestInfo {
    fn from(value: String) -> Self {
        RequestInfo::String(value)
    }
}

impl From<&str> for RequestInfo {
    fn from(value: &str) -> Self {
        RequestInfo::String(value.to_string())
    }
}

/// One of the platform's types the union `RequestOrStringOrRequestInfoSequence` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum RequestOrStringOrRequestInfoSequence {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Request"))]
    Request(Request),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Array"))]
    RequestInfoSequence(Vec<RequestInfo>),
}

impl From<Request> for RequestOrStringOrRequestInfoSequence {
    fn from(value: Request) -> Self {
        RequestOrStringOrRequestInfoSequence::Request(value)
    }
}

impl From<String> for RequestOrStringOrRequestInfoSequence {
    fn from(value: String) -> Self {
        RequestOrStringOrRequestInfoSequence::String(value)
    }
}

impl From<&str> for RequestOrStringOrRequestInfoSequence {
    fn from(value: &str) -> Self {
        RequestOrStringOrRequestInfoSequence::String(value.to_string())
    }
}

impl From<Vec<RequestInfo>> for RequestOrStringOrRequestInfoSequence {
    fn from(value: Vec<RequestInfo>) -> Self {
        RequestOrStringOrRequestInfoSequence::RequestInfoSequence(value)
    }
}

/// One of the platform's types the union `BluetoothServiceUuid` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum BluetoothServiceUuid {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "number"))]
    UnsignedLong(u32),
}

impl From<String> for BluetoothServiceUuid {
    fn from(value: String) -> Self {
        BluetoothServiceUuid::String(value)
    }
}

impl From<&str> for BluetoothServiceUuid {
    fn from(value: &str) -> Self {
        BluetoothServiceUuid::String(value.to_string())
    }
}

impl From<u32> for BluetoothServiceUuid {
    fn from(value: u32) -> Self {
        BluetoothServiceUuid::UnsignedLong(value)
    }
}

/// One of the platform's types the union `BluetoothCharacteristicUuid` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum BluetoothCharacteristicUuid {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "number"))]
    UnsignedLong(u32),
}

impl From<String> for BluetoothCharacteristicUuid {
    fn from(value: String) -> Self {
        BluetoothCharacteristicUuid::String(value)
    }
}

impl From<&str> for BluetoothCharacteristicUuid {
    fn from(value: &str) -> Self {
        BluetoothCharacteristicUuid::String(value.to_string())
    }
}

impl From<u32> for BluetoothCharacteristicUuid {
    fn from(value: u32) -> Self {
        BluetoothCharacteristicUuid::UnsignedLong(value)
    }
}

/// One of the platform's types the union `BluetoothDescriptorUuid` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum BluetoothDescriptorUuid {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "number"))]
    UnsignedLong(u32),
}

impl From<String> for BluetoothDescriptorUuid {
    fn from(value: String) -> Self {
        BluetoothDescriptorUuid::String(value)
    }
}

impl From<&str> for BluetoothDescriptorUuid {
    fn from(value: &str) -> Self {
        BluetoothDescriptorUuid::String(value.to_string())
    }
}

impl From<u32> for BluetoothDescriptorUuid {
    fn from(value: u32) -> Self {
        BluetoothDescriptorUuid::UnsignedLong(value)
    }
}

/// One of the platform's types the union `StringOrUnsignedLong` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum StringOrUnsignedLong {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "number"))]
    UnsignedLong(u32),
}

impl From<String> for StringOrUnsignedLong {
    fn from(value: String) -> Self {
        StringOrUnsignedLong::String(value)
    }
}

impl From<&str> for StringOrUnsignedLong {
    fn from(value: &str) -> Self {
        StringOrUnsignedLong::String(value.to_string())
    }
}

impl From<u32> for StringOrUnsignedLong {
    fn from(value: u32) -> Self {
        StringOrUnsignedLong::UnsignedLong(value)
    }
}

/// One of the platform's types the union `StringOrBufferSource` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum StringOrBufferSource {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    BufferSource(Vec<u8>),
}

impl From<String> for StringOrBufferSource {
    fn from(value: String) -> Self {
        StringOrBufferSource::String(value)
    }
}

impl From<&str> for StringOrBufferSource {
    fn from(value: &str) -> Self {
        StringOrBufferSource::String(value.to_string())
    }
}

impl From<Vec<u8>> for StringOrBufferSource {
    fn from(value: Vec<u8>) -> Self {
        StringOrBufferSource::BufferSource(value)
    }
}
