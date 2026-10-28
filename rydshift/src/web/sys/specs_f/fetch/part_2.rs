// What `fetch` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Request {
    /// `Request.bodyUsed`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "bodyUsed"))]
    pub fn body_used(&self) -> bool {
        match self.absent {}
    }

    /// `Request.arrayBuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "arrayBuffer", throws, promise))]
    pub fn array_buffer(&self) -> Promised<Result<Vec<u8>, JsError>> {
        match self.absent {}
    }

    /// `Request.blob`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "blob", throws, promise))]
    pub fn blob(&self) -> Promised<Result<Blob, JsError>> {
        match self.absent {}
    }

    /// `Request.bytes`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Request.bytes`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bytes", throws, promise))]
    pub fn bytes(
        &self,
        feature: crate::web::sys::features::RequestBytes,
    ) -> Promised<Result<Vec<u8>, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Request.formData`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Request.formData`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "formData", throws, promise))]
    pub fn form_data(
        &self,
        feature: crate::web::sys::features::RequestFormData,
    ) -> Promised<Result<FormData, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Request.json`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "json", throws, promise))]
    pub fn json(&self) -> Promised<Result<JsValue, JsError>> {
        match self.absent {}
    }

    /// `Request.text`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "text", throws, promise))]
    pub fn text(&self) -> Promised<Result<String, JsError>> {
        match self.absent {}
    }

    /// `Request.textStream`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Request.textStream`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "textStream", throws))]
    pub fn text_stream(
        &self,
        feature: crate::web::sys::features::RequestTextStream,
    ) -> Result<ReadableStream, JsError> {
        let _ = feature;
        match self.absent {}
    }
}

/// `Response`: [MDN](https://developer.mozilla.org/docs/Web/API/Response).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Response"))]
pub struct Response {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Response {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Response {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Response {}

impl Handle for Response {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Response {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Response"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Response {
    /// `new Response(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Response", throws))]
    pub fn new(scope: &Global) -> Result<Response, ResponseConstructorError> {
        match scope.absent {}
    }

    /// `new Response(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Response", throws))]
    pub fn new_with_body(
        scope: &Global,
        body: Option<BodyInit>,
    ) -> Result<Response, ResponseConstructorError> {
        let _ = body;
        match scope.absent {}
    }

    /// `new Response(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Response", throws))]
    pub fn new_with_body_and_init(
        scope: &Global,
        body: Option<BodyInit>,
        init: &ResponseInit,
    ) -> Result<Response, ResponseConstructorError> {
        let _ = (body, init);
        match scope.absent {}
    }

    /// `Response.error`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "Response.error"))]
    pub fn error(scope: &Global) -> Response {
        match scope.absent {}
    }

    /// `Response.redirect`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "Response.redirect", throws)
    )]
    pub fn redirect(scope: &Global, url: &str) -> Result<Response, ResponseRedirectError> {
        let _ = url;
        match scope.absent {}
    }

    /// `Response.redirect`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "Response.redirect", throws)
    )]
    pub fn redirect_with_status(
        scope: &Global,
        url: &str,
        status: u16,
    ) -> Result<Response, ResponseRedirectError> {
        let _ = (url, status);
        match scope.absent {}
    }

    /// `Response.json`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "Response.json", throws))]
    pub fn json_with_any(scope: &Global, data: &JsValue) -> Result<Response, ResponseJsonError> {
        let _ = data;
        match scope.absent {}
    }

    /// `Response.json`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "Response.json", throws))]
    pub fn json_with_any_and_response_init(
        scope: &Global,
        data: &JsValue,
        init: &ResponseInit,
    ) -> Result<Response, ResponseJsonError> {
        let _ = (data, init);
        match scope.absent {}
    }

    /// `Response.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> ResponseType {
        match self.absent {}
    }

    /// `Response.url`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "url"))]
    pub fn url(&self) -> String {
        match self.absent {}
    }
}
