// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `LineAndPositionSetting` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum LineAndPositionSetting {
    #[cfg_attr(rydshift, rydshift::host(type_of = "number"))]
    Double(f64),
    AutoKeyword(AutoKeyword),
}

impl From<f64> for LineAndPositionSetting {
    fn from(value: f64) -> Self {
        LineAndPositionSetting::Double(value)
    }
}

impl From<AutoKeyword> for LineAndPositionSetting {
    fn from(value: AutoKeyword) -> Self {
        LineAndPositionSetting::AutoKeyword(value)
    }
}

/// One of the platform's types the union `AlgorithmIdentifier` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum AlgorithmIdentifier {
    Object(JsValue),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
}

impl From<JsValue> for AlgorithmIdentifier {
    fn from(value: JsValue) -> Self {
        AlgorithmIdentifier::Object(value)
    }
}

impl From<String> for AlgorithmIdentifier {
    fn from(value: String) -> Self {
        AlgorithmIdentifier::String(value)
    }
}

impl From<&str> for AlgorithmIdentifier {
    fn from(value: &str) -> Self {
        AlgorithmIdentifier::String(value.to_string())
    }
}

/// One of the platform's types the union `MediaStreamTrackOrString` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum MediaStreamTrackOrString {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "MediaStreamTrack"))]
    MediaStreamTrack(MediaStreamTrack),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
}

impl From<MediaStreamTrack> for MediaStreamTrackOrString {
    fn from(value: MediaStreamTrack) -> Self {
        MediaStreamTrackOrString::MediaStreamTrack(value)
    }
}

impl From<String> for MediaStreamTrackOrString {
    fn from(value: String) -> Self {
        MediaStreamTrackOrString::String(value)
    }
}

impl From<&str> for MediaStreamTrackOrString {
    fn from(value: &str) -> Self {
        MediaStreamTrackOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `RequestInfo` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum RequestInfo {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Request"))]
    Request(Request),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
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
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum RequestOrStringOrRequestInfoSequence {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Request"))]
    Request(Request),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Array"))]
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
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum BluetoothServiceUuid {
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift::host(type_of = "number"))]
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
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum BluetoothCharacteristicUuid {
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift::host(type_of = "number"))]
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
