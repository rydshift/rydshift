// What `xhr` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XmlHttpRequest {
    /// `new XMLHttpRequest(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "XMLHttpRequest", throws))]
    pub fn new(scope: &Global) -> Result<XmlHttpRequest, XmlHttpRequestConstructorError> {
        match scope.absent {}
    }

    /// `XMLHttpRequest.onreadystatechange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onreadystatechange"))]
    pub fn onreadystatechange(&self) -> JsValue {
        match self.absent {}
    }

    /// `XMLHttpRequest.onreadystatechange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onreadystatechange"))]
    pub fn set_onreadystatechange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `XMLHttpRequest.readyState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "readyState"))]
    pub fn ready_state(&self) -> u16 {
        match self.absent {}
    }

    /// `XMLHttpRequest.open`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "open", throws))]
    pub fn open_with_str_and_str(
        &self,
        method: &str,
        url: &str,
    ) -> Result<(), XmlHttpRequestOpenError> {
        let _ = (method, url);
        match self.absent {}
    }

    /// `XMLHttpRequest.open`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "open", throws))]
    pub fn open_with_str_and_str_and_boolean(
        &self,
        method: &str,
        url: &str,
        async_: bool,
    ) -> Result<(), XmlHttpRequestOpenError> {
        let _ = (method, url, async_);
        match self.absent {}
    }

    /// `XMLHttpRequest.open`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "open", throws))]
    pub fn open_with_str_and_str_and_boolean_and_str(
        &self,
        method: &str,
        url: &str,
        async_: bool,
        username: Option<&str>,
    ) -> Result<(), XmlHttpRequestOpenError> {
        let _ = (method, url, async_, username);
        match self.absent {}
    }

    /// `XMLHttpRequest.open`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "open", throws))]
    pub fn open_with_str_and_str_and_boolean_and_str_and_str(
        &self,
        method: &str,
        url: &str,
        async_: bool,
        username: Option<&str>,
        password: Option<&str>,
    ) -> Result<(), XmlHttpRequestOpenError> {
        let _ = (method, url, async_, username, password);
        match self.absent {}
    }

    /// `XMLHttpRequest.setRequestHeader`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setRequestHeader", throws))]
    pub fn set_request_header(
        &self,
        name: &str,
        value: &str,
    ) -> Result<(), XmlHttpRequestSetRequestHeaderError> {
        let _ = (name, value);
        match self.absent {}
    }

    /// `XMLHttpRequest.timeout`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "timeout"))]
    pub fn timeout(&self) -> u32 {
        match self.absent {}
    }
}

impl XmlHttpRequest {
    /// `XMLHttpRequest.timeout`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "timeout", throws))]
    pub fn set_timeout(&self, value: u32) -> Result<(), InvalidAccessError> {
        let _ = value;
        match self.absent {}
    }

    /// `XMLHttpRequest.withCredentials`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "withCredentials"))]
    pub fn with_credentials(&self) -> bool {
        match self.absent {}
    }

    /// `XMLHttpRequest.withCredentials`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "withCredentials", throws))]
    pub fn set_with_credentials(&self, value: bool) -> Result<(), InvalidStateError> {
        let _ = value;
        match self.absent {}
    }

    /// `XMLHttpRequest.upload`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "upload", throws))]
    pub fn upload(&self) -> Result<XmlHttpRequestUpload, JsError> {
        match self.absent {}
    }

    /// `XMLHttpRequest.send`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "send", throws))]
    pub fn send(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `XMLHttpRequest.send`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "send", throws))]
    pub fn send_with_body(
        &self,
        body: Option<DocumentOrBlobOrBufferSourceOrFormDataOrUrlSearchParamsOrString>,
    ) -> Result<(), JsError> {
        let _ = body;
        match self.absent {}
    }

    /// `XMLHttpRequest.abort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "abort"))]
    pub fn abort(&self) {
        match self.absent {}
    }

    /// `XMLHttpRequest.responseURL`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "responseURL"))]
    pub fn response_url(&self) -> String {
        match self.absent {}
    }

    /// `XMLHttpRequest.status`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "status", throws))]
    pub fn status(&self) -> Result<u16, JsError> {
        match self.absent {}
    }

    /// `XMLHttpRequest.statusText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "statusText", throws))]
    pub fn status_text(&self) -> Result<String, JsError> {
        match self.absent {}
    }
}
