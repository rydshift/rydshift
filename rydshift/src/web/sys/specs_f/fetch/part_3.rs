// What `fetch` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Response {
    /// `Response.redirected`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "redirected"))]
    pub fn redirected(&self) -> bool {
        match self.absent {}
    }

    /// `Response.status`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "status"))]
    pub fn status(&self) -> u16 {
        match self.absent {}
    }

    /// `Response.ok`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ok"))]
    pub fn ok(&self) -> bool {
        match self.absent {}
    }

    /// `Response.statusText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "statusText"))]
    pub fn status_text(&self) -> String {
        match self.absent {}
    }

    /// `Response.headers`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "headers"))]
    pub fn headers(&self) -> Headers {
        match self.absent {}
    }

    /// `Response.clone`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clone", throws))]
    pub fn clone_response(&self) -> Result<Response, JsError> {
        match self.absent {}
    }

    /// `Response.body`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "body"))]
    pub fn body(&self) -> Option<ReadableStream> {
        match self.absent {}
    }

    /// `Response.bodyUsed`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "bodyUsed"))]
    pub fn body_used(&self) -> bool {
        match self.absent {}
    }

    /// `Response.arrayBuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "arrayBuffer", throws, promise))]
    pub fn array_buffer(&self) -> Promised<Result<Vec<u8>, JsError>> {
        match self.absent {}
    }

    /// `Response.blob`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "blob", throws, promise))]
    pub fn blob(&self) -> Promised<Result<Blob, JsError>> {
        match self.absent {}
    }
}

impl Response {
    /// `Response.bytes`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Response.bytes`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bytes", throws, promise))]
    pub fn bytes(
        &self,
        feature: crate::web::sys::features::ResponseBytes,
    ) -> Promised<Result<Vec<u8>, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Response.formData`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Response.formData`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "formData", throws, promise))]
    pub fn form_data(
        &self,
        feature: crate::web::sys::features::ResponseFormData,
    ) -> Promised<Result<FormData, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Response.json`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "json", throws, promise))]
    pub fn json(&self) -> Promised<Result<JsValue, JsError>> {
        match self.absent {}
    }

    /// `Response.text`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "text", throws, promise))]
    pub fn text(&self) -> Promised<Result<String, JsError>> {
        match self.absent {}
    }

    /// `Response.textStream`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Response.textStream`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "textStream", throws))]
    pub fn text_stream(
        &self,
        feature: crate::web::sys::features::ResponseTextStream,
    ) -> Result<ReadableStream, JsError> {
        let _ = feature;
        match self.absent {}
    }
}

/// `FetchLaterResult`: [MDN](https://developer.mozilla.org/docs/Web/API/FetchLaterResult).
/// Shipped by Blink, not by every engine (browser-compat-data `api.FetchLaterResult`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "FetchLaterResult"))]
pub struct FetchLaterResult {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for FetchLaterResult {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FetchLaterResult {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FetchLaterResult {}

impl Handle for FetchLaterResult {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FetchLaterResult {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "FetchLaterResult"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl FetchLaterResult {
    /// `FetchLaterResult.activated`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.FetchLaterResult.activated`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "activated"))]
    pub fn activated(&self) -> bool {
        match self.absent {}
    }
}
