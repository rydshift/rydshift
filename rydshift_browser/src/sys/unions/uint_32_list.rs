// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `Uint32List` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum Uint32List {
    Uint32Array(JsValue),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Array"))]
    GLuintSequence(Vec<u32>),
}

impl From<JsValue> for Uint32List {
    fn from(value: JsValue) -> Self {
        Uint32List::Uint32Array(value)
    }
}

impl From<Vec<u32>> for Uint32List {
    fn from(value: Vec<u32>) -> Self {
        Uint32List::GLuintSequence(value)
    }
}

/// One of the platform's types the union `Int32List` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum Int32List {
    Int32Array(JsValue),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Array"))]
    GLintSequence(Vec<i32>),
}

impl From<JsValue> for Int32List {
    fn from(value: JsValue) -> Self {
        Int32List::Int32Array(value)
    }
}

impl From<Vec<i32>> for Int32List {
    fn from(value: Vec<i32>) -> Self {
        Int32List::GLintSequence(value)
    }
}

/// One of the platform's types the union `Int32ArrayOrGLintSequence` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum Int32ArrayOrGLintSequence {
    Int32Array(JsValue),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Array"))]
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
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum Int32ArrayOrGLsizeiSequence {
    Int32Array(JsValue),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Array"))]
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

/// One of the platform's types the union `BlobPart` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum BlobPart {
    BufferSource(Vec<u8>),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Blob"))]
    Blob(Blob),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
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

/// One of the platform's types the union `XrWebGlRenderingContext` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum XrWebGlRenderingContext {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebGLRenderingContext"))]
    WebGlRenderingContext(WebGlRenderingContext),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebGL2RenderingContext"))]
    WebGl2RenderingContext(WebGl2RenderingContext),
}

impl From<WebGlRenderingContext> for XrWebGlRenderingContext {
    fn from(value: WebGlRenderingContext) -> Self {
        XrWebGlRenderingContext::WebGlRenderingContext(value)
    }
}

impl From<WebGl2RenderingContext> for XrWebGlRenderingContext {
    fn from(value: WebGl2RenderingContext) -> Self {
        XrWebGlRenderingContext::WebGl2RenderingContext(value)
    }
}

/// One of the platform's types the union `StringOrTrustedScriptUrl` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum StringOrTrustedScriptUrl {
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "TrustedScriptURL"))]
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

/// One of the platform's types the union `UrlPatternInput` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum UrlPatternInput {
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    UrlPatternInit(Box<UrlPatternInit>),
}

impl From<String> for UrlPatternInput {
    fn from(value: String) -> Self {
        UrlPatternInput::String(value)
    }
}

impl From<&str> for UrlPatternInput {
    fn from(value: &str) -> Self {
        UrlPatternInput::String(value.to_string())
    }
}

impl From<UrlPatternInit> for UrlPatternInput {
    fn from(value: UrlPatternInit) -> Self {
        UrlPatternInput::UrlPatternInit(Box::new(value))
    }
}
