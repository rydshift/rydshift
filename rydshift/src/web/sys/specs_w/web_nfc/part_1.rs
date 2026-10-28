// What `web-nfc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl NdefReader {
    /// `new NDEFReader(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReader.NDEFReader`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "NDEFReader"))]
    pub fn new(scope: &Window, feature: crate::web::sys::features::NdefReader) -> NdefReader {
        let _ = feature;
        match scope.absent {}
    }

    /// `NDEFReader.onreading`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReader.reading_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onreading"))]
    pub fn onreading(&self) -> JsValue {
        match self.absent {}
    }

    /// `NDEFReader.onreading`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReader.reading_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onreading"))]
    pub fn set_onreading(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `NDEFReader.onreadingerror`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReader.readingerror_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onreadingerror"))]
    pub fn onreadingerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `NDEFReader.onreadingerror`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReader.readingerror_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onreadingerror"))]
    pub fn set_onreadingerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `NDEFReader.scan`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReader.scan`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scan", throws, promise))]
    pub fn scan(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `NDEFReader.scan`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReader.scan`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scan", throws, promise))]
    pub fn scan_with_options(&self, options: &NdefScanOptions) -> Promised<Result<(), JsError>> {
        let _ = options;
        match self.absent {}
    }

    /// `NDEFReader.write`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReader.write`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "write", throws, promise))]
    pub fn write(&self, message: NdefMessageSource) -> Promised<Result<(), JsError>> {
        let _ = message;
        match self.absent {}
    }

    /// `NDEFReader.write`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReader.write`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "write", throws, promise))]
    pub fn write_with_options(
        &self,
        message: NdefMessageSource,
        options: &NdefWriteOptions,
    ) -> Promised<Result<(), JsError>> {
        let _ = (message, options);
        match self.absent {}
    }

    /// `NDEFReader.makeReadOnly`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReader.makeReadOnly`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "makeReadOnly", throws, promise))]
    pub fn make_read_only(
        &self,
        feature: crate::web::sys::features::NdefReaderMakeReadOnly,
    ) -> Promised<Result<(), JsError>> {
        let _ = feature;
        match self.absent {}
    }
}

impl NdefReader {
    /// `NDEFReader.makeReadOnly`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReader.makeReadOnly`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "makeReadOnly", throws, promise))]
    pub fn make_read_only_with_options(
        &self,
        feature: crate::web::sys::features::NdefReaderMakeReadOnly,
        options: &NdefMakeReadOnlyOptions,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, options);
        match self.absent {}
    }
}

/// `NDEFReadingEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/NDEFReadingEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReadingEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "NDEFReadingEvent"))]
pub struct NdefReadingEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for NdefReadingEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for NdefReadingEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NdefReadingEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NdefReadingEvent {}

impl Handle for NdefReadingEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NdefReadingEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "NDEFReadingEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl NdefReadingEvent {
    /// `new NDEFReadingEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReadingEvent.NDEFReadingEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "NDEFReadingEvent"))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::NdefReadingEvent,
        type_: &str,
        reading_event_init_dict: &NdefReadingEventInit,
    ) -> NdefReadingEvent {
        let _ = (feature, type_, reading_event_init_dict);
        match scope.absent {}
    }

    /// `NDEFReadingEvent.serialNumber`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReadingEvent.serialNumber`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "serialNumber"))]
    pub fn serial_number(&self) -> String {
        match self.absent {}
    }

    /// `NDEFReadingEvent.message`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReadingEvent.message`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "message"))]
    pub fn message(&self) -> NdefMessage {
        match self.absent {}
    }
}

/// The dictionary `NDEFMessageInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct NdefMessageInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "records"))]
    pub records: Vec<NdefRecordInit>,
}
