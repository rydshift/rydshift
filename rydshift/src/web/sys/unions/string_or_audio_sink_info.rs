// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `StringOrAudioSinkInfo` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum StringOrAudioSinkInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AudioSinkInfo"))]
    AudioSinkInfo(AudioSinkInfo),
}

impl From<String> for StringOrAudioSinkInfo {
    fn from(value: String) -> Self {
        StringOrAudioSinkInfo::String(value)
    }
}

impl From<&str> for StringOrAudioSinkInfo {
    fn from(value: &str) -> Self {
        StringOrAudioSinkInfo::String(value.to_string())
    }
}

impl From<AudioSinkInfo> for StringOrAudioSinkInfo {
    fn from(value: AudioSinkInfo) -> Self {
        StringOrAudioSinkInfo::AudioSinkInfo(value)
    }
}

/// One of the platform's types the union `StringOrAudioSinkOptions` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum StringOrAudioSinkOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    AudioSinkOptions(Box<AudioSinkOptions>),
}

impl From<String> for StringOrAudioSinkOptions {
    fn from(value: String) -> Self {
        StringOrAudioSinkOptions::String(value)
    }
}

impl From<&str> for StringOrAudioSinkOptions {
    fn from(value: &str) -> Self {
        StringOrAudioSinkOptions::String(value.to_string())
    }
}

impl From<AudioSinkOptions> for StringOrAudioSinkOptions {
    fn from(value: AudioSinkOptions) -> Self {
        StringOrAudioSinkOptions::AudioSinkOptions(Box::new(value))
    }
}

/// One of the platform's types the union `AlgorithmIdentifier` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum AlgorithmIdentifier {
    Object(JsValue),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Array"))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ImageBitmap"))]
    ImageBitmap(ImageBitmap),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ImageData"))]
    ImageData(ImageData),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLImageElement"))]
    HtmlImageElement(HtmlImageElement),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLCanvasElement"))]
    HtmlCanvasElement(HtmlCanvasElement),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLVideoElement"))]
    HtmlVideoElement(HtmlVideoElement),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "OffscreenCanvas"))]
    OffscreenCanvas(OffscreenCanvas),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "VideoFrame"))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Array"))]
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
