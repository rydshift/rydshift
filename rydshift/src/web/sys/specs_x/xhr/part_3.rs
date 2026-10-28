// What `xhr` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl FormData {
    /// `FormData.set`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "set"))]
    pub fn set_with_str_and_str(&self, name: &str, value: &str) {
        let _ = (name, value);
        match self.absent {}
    }

    /// `FormData.set`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "set"))]
    pub fn set_with_str_and_blob(&self, name: &str, blob_value: &Blob) {
        let _ = (name, blob_value);
        match self.absent {}
    }

    /// `FormData.set`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "set"))]
    pub fn set_with_str_and_blob_and_str(&self, name: &str, blob_value: &Blob, filename: &str) {
        let _ = (name, blob_value, filename);
        match self.absent {}
    }

    /// `FormData.entries`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "entries"))]
    pub fn entries(&self) -> Vec<(String, FormDataEntryValue)> {
        match self.absent {}
    }

    /// `FormData.keys`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "keys"))]
    pub fn keys(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `FormData.values`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "values"))]
    pub fn values(&self) -> Vec<FormDataEntryValue> {
        match self.absent {}
    }
}

/// `ProgressEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/ProgressEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ProgressEvent"))]
pub struct ProgressEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for ProgressEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for ProgressEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ProgressEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ProgressEvent {}

impl Handle for ProgressEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ProgressEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ProgressEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ProgressEvent {
    /// `new ProgressEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ProgressEvent", throws))]
    pub fn new(scope: &Global, type_: &str) -> Result<ProgressEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new ProgressEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ProgressEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Global,
        type_: &str,
        event_init_dict: &ProgressEventInit,
    ) -> Result<ProgressEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `ProgressEvent.lengthComputable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lengthComputable"))]
    pub fn length_computable(&self) -> bool {
        match self.absent {}
    }

    /// `ProgressEvent.loaded`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "loaded"))]
    pub fn loaded(&self) -> f64 {
        match self.absent {}
    }

    /// `ProgressEvent.total`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "total"))]
    pub fn total(&self) -> f64 {
        match self.absent {}
    }
}

/// The enumeration `XMLHttpRequestResponseType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XmlHttpRequestResponseType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = ""))]
    Empty,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "arraybuffer"))]
    Arraybuffer,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "blob"))]
    Blob,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "document"))]
    Document,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "json"))]
    Json,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "text"))]
    Text,
}

/// The dictionary `ProgressEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ProgressEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "lengthComputable"))]
    pub length_computable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "loaded"))]
    pub loaded: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "total"))]
    pub total: Option<f64>,
}
