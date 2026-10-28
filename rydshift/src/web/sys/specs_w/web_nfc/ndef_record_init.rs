// What `web-nfc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `NDEFRecordInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct NdefRecordInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "recordType"))]
    pub record_type: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "mediaType"))]
    pub media_type: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "id"))]
    pub id: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "encoding"))]
    pub encoding: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "lang"))]
    pub lang: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "data"))]
    pub data: Option<JsValue>,
}

/// The dictionary `NDEFScanOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct NdefScanOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signal"))]
    pub signal: Option<AbortSignal>,
}

/// The dictionary `NDEFWriteOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct NdefWriteOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "overwrite"))]
    pub overwrite: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signal"))]
    pub signal: Option<Option<AbortSignal>>,
}

/// The dictionary `NDEFMakeReadOnlyOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct NdefMakeReadOnlyOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signal"))]
    pub signal: Option<Option<AbortSignal>>,
}

/// The dictionary `NDEFReadingEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct NdefReadingEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "serialNumber"))]
    pub serial_number: Option<Option<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "message"))]
    pub message: NdefMessageInit,
}
