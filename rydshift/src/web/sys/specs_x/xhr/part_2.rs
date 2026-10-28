// What `xhr` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XmlHttpRequest {
    /// `XMLHttpRequest.getResponseHeader`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getResponseHeader", throws))]
    pub fn get_response_header(&self, name: &str) -> Result<Option<String>, JsError> {
        let _ = name;
        match self.absent {}
    }

    /// `XMLHttpRequest.getAllResponseHeaders`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAllResponseHeaders"))]
    pub fn get_all_response_headers(&self) -> String {
        match self.absent {}
    }

    /// `XMLHttpRequest.overrideMimeType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "overrideMimeType", throws))]
    pub fn override_mime_type(&self, mime: &str) -> Result<(), InvalidStateError> {
        let _ = mime;
        match self.absent {}
    }

    /// `XMLHttpRequest.responseType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "responseType"))]
    pub fn response_type(&self) -> XmlHttpRequestResponseType {
        match self.absent {}
    }

    /// `XMLHttpRequest.responseType`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "responseType", throws))]
    pub fn set_response_type(
        &self,
        value: XmlHttpRequestResponseType,
    ) -> Result<(), XmlHttpRequestSetResponseTypeError> {
        let _ = value;
        match self.absent {}
    }

    /// `XMLHttpRequest.response`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "response", throws))]
    pub fn response(&self) -> Result<JsValue, XmlHttpRequestResponseError> {
        match self.absent {}
    }

    /// `XMLHttpRequest.responseText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "responseText", throws))]
    pub fn response_text(&self) -> Result<String, InvalidStateError> {
        match self.absent {}
    }

    /// `XMLHttpRequest.responseXML`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "responseXML", throws))]
    pub fn response_xml(&self) -> Result<Option<Document>, InvalidStateError> {
        match self.absent {}
    }
}

impl XmlHttpRequest {
    /// `XMLHttpRequest.UNSENT`.
    pub const UNSENT: u16 = 0;

    /// `XMLHttpRequest.OPENED`.
    pub const OPENED: u16 = 1;

    /// `XMLHttpRequest.HEADERS_RECEIVED`.
    pub const HEADERS_RECEIVED: u16 = 2;

    /// `XMLHttpRequest.LOADING`.
    pub const LOADING: u16 = 3;

    /// `XMLHttpRequest.DONE`.
    pub const DONE: u16 = 4;
}

/// `FormData`: [MDN](https://developer.mozilla.org/docs/Web/API/FormData).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "FormData"))]
pub struct FormData {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for FormData {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FormData {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FormData {}

impl Handle for FormData {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FormData {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "FormData"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl FormData {
    /// `new FormData(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "FormData", throws))]
    pub fn new(scope: &Global) -> Result<FormData, FormDataConstructorError> {
        match scope.absent {}
    }

    /// `new FormData(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "FormData", throws))]
    pub fn new_with_form(
        scope: &Global,
        form: &HtmlFormElement,
    ) -> Result<FormData, FormDataConstructorError> {
        let _ = form;
        match scope.absent {}
    }

    /// `new FormData(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "FormData", throws))]
    pub fn new_with_form_and_submitter(
        scope: &Global,
        form: &HtmlFormElement,
        submitter: Option<&HtmlElement>,
    ) -> Result<FormData, FormDataConstructorError> {
        let _ = (form, submitter);
        match scope.absent {}
    }

    /// `FormData.append`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "append"))]
    pub fn append_with_str_and_str(&self, name: &str, value: &str) {
        let _ = (name, value);
        match self.absent {}
    }

    /// `FormData.append`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "append"))]
    pub fn append_with_str_and_blob(&self, name: &str, blob_value: &Blob) {
        let _ = (name, blob_value);
        match self.absent {}
    }

    /// `FormData.append`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "append"))]
    pub fn append_with_str_and_blob_and_str(&self, name: &str, blob_value: &Blob, filename: &str) {
        let _ = (name, blob_value, filename);
        match self.absent {}
    }

    /// `FormData.delete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "delete"))]
    pub fn delete(&self, name: &str) {
        let _ = name;
        match self.absent {}
    }

    /// `FormData.get`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "get"))]
    pub fn get(&self, name: &str) -> Option<FormDataEntryValue> {
        let _ = name;
        match self.absent {}
    }

    /// `FormData.getAll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAll"))]
    pub fn get_all(&self, name: &str) -> Vec<FormDataEntryValue> {
        let _ = name;
        match self.absent {}
    }

    /// `FormData.has`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "has"))]
    pub fn has(&self, name: &str) -> bool {
        let _ = name;
        match self.absent {}
    }
}
