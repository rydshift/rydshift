// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `BlobPart` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum BlobPart {
    BufferSource(Vec<u8>),
    Blob(Blob),
    String(String),
}

impl From<Vec<u8>> for BlobPart {
    fn from(value: Vec<u8>) -> Self {
        BlobPart::BufferSource(value)
    }
}

impl From<Blob> for BlobPart {
    fn from(value: Blob) -> Self {
        BlobPart::Blob(value)
    }
}

impl From<String> for BlobPart {
    fn from(value: String) -> Self {
        BlobPart::String(value)
    }
}

impl From<&str> for BlobPart {
    fn from(value: &str) -> Self {
        BlobPart::String(value.to_string())
    }
}

/// One of the platform's types the union `IdbObjectStoreOrIdbIndexOrIdbCursor` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum IdbObjectStoreOrIdbIndexOrIdbCursor {
    IdbObjectStore(IdbObjectStore),
    IdbIndex(IdbIndex),
    IdbCursor(IdbCursor),
}

impl From<IdbObjectStore> for IdbObjectStoreOrIdbIndexOrIdbCursor {
    fn from(value: IdbObjectStore) -> Self {
        IdbObjectStoreOrIdbIndexOrIdbCursor::IdbObjectStore(value)
    }
}

impl From<IdbIndex> for IdbObjectStoreOrIdbIndexOrIdbCursor {
    fn from(value: IdbIndex) -> Self {
        IdbObjectStoreOrIdbIndexOrIdbCursor::IdbIndex(value)
    }
}

impl From<IdbCursor> for IdbObjectStoreOrIdbIndexOrIdbCursor {
    fn from(value: IdbCursor) -> Self {
        IdbObjectStoreOrIdbIndexOrIdbCursor::IdbCursor(value)
    }
}

/// One of the platform's types the union `StringOrStringSequence` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum StringOrStringSequence {
    String(String),
    StringSequence(Vec<String>),
}

impl From<String> for StringOrStringSequence {
    fn from(value: String) -> Self {
        StringOrStringSequence::String(value)
    }
}

impl From<&str> for StringOrStringSequence {
    fn from(value: &str) -> Self {
        StringOrStringSequence::String(value.to_string())
    }
}

impl From<Vec<String>> for StringOrStringSequence {
    fn from(value: Vec<String>) -> Self {
        StringOrStringSequence::StringSequence(value)
    }
}

/// One of the platform's types the union `IdbObjectStoreOrIdbIndex` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum IdbObjectStoreOrIdbIndex {
    IdbObjectStore(IdbObjectStore),
    IdbIndex(IdbIndex),
}

impl From<IdbObjectStore> for IdbObjectStoreOrIdbIndex {
    fn from(value: IdbObjectStore) -> Self {
        IdbObjectStoreOrIdbIndex::IdbObjectStore(value)
    }
}

impl From<IdbIndex> for IdbObjectStoreOrIdbIndex {
    fn from(value: IdbIndex) -> Self {
        IdbObjectStoreOrIdbIndex::IdbIndex(value)
    }
}

/// One of the platform's types the union `StringOrTrustedScriptUrl` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum StringOrTrustedScriptUrl {
    String(String),
    TrustedScriptUrl(TrustedScriptUrl),
}

impl From<String> for StringOrTrustedScriptUrl {
    fn from(value: String) -> Self {
        StringOrTrustedScriptUrl::String(value)
    }
}

impl From<&str> for StringOrTrustedScriptUrl {
    fn from(value: &str) -> Self {
        StringOrTrustedScriptUrl::String(value.to_string())
    }
}

impl From<TrustedScriptUrl> for StringOrTrustedScriptUrl {
    fn from(value: TrustedScriptUrl) -> Self {
        StringOrTrustedScriptUrl::TrustedScriptUrl(value)
    }
}

/// One of the platform's types the union `Int32ArrayOrGLintSequence` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum Int32ArrayOrGLintSequence {
    Int32Array(JsValue),
    GLintSequence(Vec<i32>),
}

impl From<JsValue> for Int32ArrayOrGLintSequence {
    fn from(value: JsValue) -> Self {
        Int32ArrayOrGLintSequence::Int32Array(value)
    }
}

impl From<Vec<i32>> for Int32ArrayOrGLintSequence {
    fn from(value: Vec<i32>) -> Self {
        Int32ArrayOrGLintSequence::GLintSequence(value)
    }
}

/// One of the platform's types the union `Int32ArrayOrGLsizeiSequence` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum Int32ArrayOrGLsizeiSequence {
    Int32Array(JsValue),
    GLsizeiSequence(Vec<i32>),
}

impl From<JsValue> for Int32ArrayOrGLsizeiSequence {
    fn from(value: JsValue) -> Self {
        Int32ArrayOrGLsizeiSequence::Int32Array(value)
    }
}

impl From<Vec<i32>> for Int32ArrayOrGLsizeiSequence {
    fn from(value: Vec<i32>) -> Self {
        Int32ArrayOrGLsizeiSequence::GLsizeiSequence(value)
    }
}

/// One of the platform's types the union `RequestInfo` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum RequestInfo {
    Request(Request),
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
