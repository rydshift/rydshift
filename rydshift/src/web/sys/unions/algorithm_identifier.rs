// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `AlgorithmIdentifier` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum AlgorithmIdentifier {
    Object(JsValue),
    String(String),
}

impl From<JsValue> for AlgorithmIdentifier {
    fn from(value: JsValue) -> Self {
        AlgorithmIdentifier::Object(value)
    }
}

impl From<String> for AlgorithmIdentifier {
    fn from(value: String) -> Self {
        AlgorithmIdentifier::String(value)
    }
}

impl From<&str> for AlgorithmIdentifier {
    fn from(value: &str) -> Self {
        AlgorithmIdentifier::String(value.to_string())
    }
}

/// One of the platform's types the union `BufferSourceOrJsonWebKey` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum BufferSourceOrJsonWebKey {
    BufferSource(Vec<u8>),
    JsonWebKey(Box<JsonWebKey>),
}

impl From<Vec<u8>> for BufferSourceOrJsonWebKey {
    fn from(value: Vec<u8>) -> Self {
        BufferSourceOrJsonWebKey::BufferSource(value)
    }
}

impl From<JsonWebKey> for BufferSourceOrJsonWebKey {
    fn from(value: JsonWebKey) -> Self {
        BufferSourceOrJsonWebKey::JsonWebKey(Box::new(value))
    }
}

/// One of the platform's types the union `Float32List` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum Float32List {
    Float32Array(JsValue),
    GLfloatSequence(Vec<f32>),
}

impl From<JsValue> for Float32List {
    fn from(value: JsValue) -> Self {
        Float32List::Float32Array(value)
    }
}

impl From<Vec<f32>> for Float32List {
    fn from(value: Vec<f32>) -> Self {
        Float32List::GLfloatSequence(value)
    }
}

/// One of the platform's types the union `TexImageSource` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum TexImageSource {
    ImageBitmap(ImageBitmap),
    ImageData(ImageData),
    HtmlImageElement(HtmlImageElement),
    HtmlCanvasElement(HtmlCanvasElement),
    HtmlVideoElement(HtmlVideoElement),
    OffscreenCanvas(OffscreenCanvas),
    VideoFrame(VideoFrame),
}

impl From<ImageBitmap> for TexImageSource {
    fn from(value: ImageBitmap) -> Self {
        TexImageSource::ImageBitmap(value)
    }
}

impl From<ImageData> for TexImageSource {
    fn from(value: ImageData) -> Self {
        TexImageSource::ImageData(value)
    }
}

impl From<HtmlImageElement> for TexImageSource {
    fn from(value: HtmlImageElement) -> Self {
        TexImageSource::HtmlImageElement(value)
    }
}

impl From<HtmlCanvasElement> for TexImageSource {
    fn from(value: HtmlCanvasElement) -> Self {
        TexImageSource::HtmlCanvasElement(value)
    }
}

impl From<HtmlVideoElement> for TexImageSource {
    fn from(value: HtmlVideoElement) -> Self {
        TexImageSource::HtmlVideoElement(value)
    }
}

impl From<OffscreenCanvas> for TexImageSource {
    fn from(value: OffscreenCanvas) -> Self {
        TexImageSource::OffscreenCanvas(value)
    }
}

impl From<VideoFrame> for TexImageSource {
    fn from(value: VideoFrame) -> Self {
        TexImageSource::VideoFrame(value)
    }
}

/// One of the platform's types the union `Int32List` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum Int32List {
    Int32Array(JsValue),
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

/// One of the platform's types the union `Uint32List` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum Uint32List {
    Uint32Array(JsValue),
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

/// One of the platform's types the union `GpuExtent3D` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum GpuExtent3D {
    GpuIntegerCoordinateSequence(Vec<u32>),
    GpuExtent3DDict(Box<GpuExtent3DDict>),
}

impl From<Vec<u32>> for GpuExtent3D {
    fn from(value: Vec<u32>) -> Self {
        GpuExtent3D::GpuIntegerCoordinateSequence(value)
    }
}

impl From<GpuExtent3DDict> for GpuExtent3D {
    fn from(value: GpuExtent3DDict) -> Self {
        GpuExtent3D::GpuExtent3DDict(Box::new(value))
    }
}

/// One of the platform's types the union `GpuColor` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum GpuColor {
    DoubleSequence(Vec<f64>),
    GpuColorDict(Box<GpuColorDict>),
}

impl From<Vec<f64>> for GpuColor {
    fn from(value: Vec<f64>) -> Self {
        GpuColor::DoubleSequence(value)
    }
}

impl From<GpuColorDict> for GpuColor {
    fn from(value: GpuColorDict) -> Self {
        GpuColor::GpuColorDict(Box::new(value))
    }
}
