// What `FileAPI` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl FileReader {
    /// `new FileReader(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "FileReader", throws))]
    pub fn new(scope: &Global) -> Result<FileReader, JsError> {
        match scope.absent {}
    }

    /// `FileReader.readAsArrayBuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "readAsArrayBuffer", throws))]
    pub fn read_as_array_buffer(&self, blob: &Blob) -> Result<(), JsError> {
        let _ = blob;
        match self.absent {}
    }

    /// `FileReader.readAsBinaryString`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FileReader.readAsBinaryString`).
    #[cfg_attr(rydshift, rydshift::host(method = "readAsBinaryString", throws))]
    pub fn read_as_binary_string(&self, blob: &Blob) -> Result<(), JsError> {
        let _ = blob;
        match self.absent {}
    }

    /// `FileReader.readAsText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "readAsText", throws))]
    pub fn read_as_text(&self, blob: &Blob) -> Result<(), JsError> {
        let _ = blob;
        match self.absent {}
    }

    /// `FileReader.readAsText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "readAsText", throws))]
    pub fn read_as_text_with_encoding(&self, blob: &Blob, encoding: &str) -> Result<(), JsError> {
        let _ = (blob, encoding);
        match self.absent {}
    }

    /// `FileReader.readAsDataURL`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "readAsDataURL", throws))]
    pub fn read_as_data_url(&self, blob: &Blob) -> Result<(), JsError> {
        let _ = blob;
        match self.absent {}
    }

    /// `FileReader.abort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "abort"))]
    pub fn abort(&self) {
        match self.absent {}
    }

    /// `FileReader.readyState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "readyState"))]
    pub fn ready_state(&self) -> u16 {
        match self.absent {}
    }

    /// `FileReader.result`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "result", throws))]
    pub fn result(&self) -> Result<JsValue, JsError> {
        match self.absent {}
    }

    /// `FileReader.error`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "error"))]
    pub fn error(&self) -> Option<DomException> {
        match self.absent {}
    }
}

impl FileReader {
    /// `FileReader.onloadstart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onloadstart"))]
    pub fn onloadstart(&self) -> JsValue {
        match self.absent {}
    }

    /// `FileReader.onloadstart`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onloadstart"))]
    pub fn set_onloadstart(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `FileReader.onprogress`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onprogress"))]
    pub fn onprogress(&self) -> JsValue {
        match self.absent {}
    }

    /// `FileReader.onprogress`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onprogress"))]
    pub fn set_onprogress(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `FileReader.onload`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onload"))]
    pub fn onload(&self) -> JsValue {
        match self.absent {}
    }

    /// `FileReader.onload`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onload"))]
    pub fn set_onload(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `FileReader.onabort`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onabort"))]
    pub fn onabort(&self) -> JsValue {
        match self.absent {}
    }

    /// `FileReader.onabort`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onabort"))]
    pub fn set_onabort(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `FileReader.onerror`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onerror"))]
    pub fn onerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `FileReader.onerror`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onerror"))]
    pub fn set_onerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl FileReader {
    /// `FileReader.onloadend`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onloadend"))]
    pub fn onloadend(&self) -> JsValue {
        match self.absent {}
    }

    /// `FileReader.onloadend`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onloadend"))]
    pub fn set_onloadend(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl FileReader {
    /// `FileReader.EMPTY`.
    pub const EMPTY: u16 = 0;

    /// `FileReader.LOADING`.
    pub const LOADING: u16 = 1;

    /// `FileReader.DONE`.
    pub const DONE: u16 = 2;
}
