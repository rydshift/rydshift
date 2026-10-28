// What `web-nfc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `NDEFMessage`: [MDN](https://developer.mozilla.org/docs/Web/API/NDEFMessage).
/// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFMessage`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "NDEFMessage"))]
pub struct NdefMessage {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for NdefMessage {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NdefMessage {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NdefMessage {}

impl Handle for NdefMessage {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NdefMessage {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "NDEFMessage"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl NdefMessage {
    /// `new NDEFMessage(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFMessage.NDEFMessage`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "NDEFMessage"))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::NdefMessage,
        message_init: &NdefMessageInit,
    ) -> NdefMessage {
        let _ = (feature, message_init);
        match scope.absent {}
    }

    /// `NDEFMessage.records`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFMessage.records`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "records"))]
    pub fn records(&self) -> Vec<NdefRecord> {
        match self.absent {}
    }
}

/// `NDEFRecord`: [MDN](https://developer.mozilla.org/docs/Web/API/NDEFRecord).
/// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFRecord`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "NDEFRecord"))]
pub struct NdefRecord {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for NdefRecord {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NdefRecord {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NdefRecord {}

impl Handle for NdefRecord {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NdefRecord {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "NDEFRecord"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl NdefRecord {
    /// `new NDEFRecord(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFRecord.NDEFRecord`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "NDEFRecord"))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::NdefRecord,
        record_init: &NdefRecordInit,
    ) -> NdefRecord {
        let _ = (feature, record_init);
        match scope.absent {}
    }

    /// `NDEFRecord.recordType`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFRecord.recordType`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "recordType"))]
    pub fn record_type(&self) -> String {
        match self.absent {}
    }

    /// `NDEFRecord.mediaType`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFRecord.mediaType`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "mediaType"))]
    pub fn media_type(&self) -> Option<String> {
        match self.absent {}
    }

    /// `NDEFRecord.id`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFRecord.id`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "id"))]
    pub fn id(&self) -> Option<String> {
        match self.absent {}
    }

    /// `NDEFRecord.data`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFRecord.data`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "data"))]
    pub fn data(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// `NDEFRecord.encoding`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFRecord.encoding`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "encoding"))]
    pub fn encoding(&self) -> Option<String> {
        match self.absent {}
    }

    /// `NDEFRecord.lang`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFRecord.lang`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lang"))]
    pub fn lang(&self) -> Option<String> {
        match self.absent {}
    }

    /// `NDEFRecord.toRecords`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFRecord.toRecords`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toRecords"))]
    pub fn to_records(&self) -> Option<Vec<NdefRecord>> {
        match self.absent {}
    }
}

/// `NDEFReader`: [MDN](https://developer.mozilla.org/docs/Web/API/NDEFReader).
/// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReader`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "NDEFReader"))]
pub struct NdefReader {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for NdefReader {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for NdefReader {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NdefReader {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NdefReader {}

impl Handle for NdefReader {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NdefReader {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "NDEFReader"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
