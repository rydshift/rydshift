// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `LanguageModelMessageValue` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum LanguageModelMessageValue {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLImageElement"))]
    HtmlImageElement(HtmlImageElement),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGImageElement"))]
    SvgImageElement(SvgImageElement),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLVideoElement"))]
    HtmlVideoElement(HtmlVideoElement),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLCanvasElement"))]
    HtmlCanvasElement(HtmlCanvasElement),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ImageBitmap"))]
    ImageBitmap(ImageBitmap),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "OffscreenCanvas"))]
    OffscreenCanvas(OffscreenCanvas),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "VideoFrame"))]
    VideoFrame(VideoFrame),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Blob"))]
    Blob(Blob),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ImageData"))]
    ImageData(ImageData),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "AudioBuffer"))]
    AudioBuffer(AudioBuffer),
    BufferSource(Vec<u8>),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
}

impl From<HtmlImageElement> for LanguageModelMessageValue {
    fn from(value: HtmlImageElement) -> Self {
        LanguageModelMessageValue::HtmlImageElement(value)
    }
}

impl From<SvgImageElement> for LanguageModelMessageValue {
    fn from(value: SvgImageElement) -> Self {
        LanguageModelMessageValue::SvgImageElement(value)
    }
}

impl From<HtmlVideoElement> for LanguageModelMessageValue {
    fn from(value: HtmlVideoElement) -> Self {
        LanguageModelMessageValue::HtmlVideoElement(value)
    }
}

impl From<HtmlCanvasElement> for LanguageModelMessageValue {
    fn from(value: HtmlCanvasElement) -> Self {
        LanguageModelMessageValue::HtmlCanvasElement(value)
    }
}

impl From<ImageBitmap> for LanguageModelMessageValue {
    fn from(value: ImageBitmap) -> Self {
        LanguageModelMessageValue::ImageBitmap(value)
    }
}

impl From<OffscreenCanvas> for LanguageModelMessageValue {
    fn from(value: OffscreenCanvas) -> Self {
        LanguageModelMessageValue::OffscreenCanvas(value)
    }
}

impl From<VideoFrame> for LanguageModelMessageValue {
    fn from(value: VideoFrame) -> Self {
        LanguageModelMessageValue::VideoFrame(value)
    }
}

impl From<Blob> for LanguageModelMessageValue {
    fn from(value: Blob) -> Self {
        LanguageModelMessageValue::Blob(value)
    }
}

impl From<ImageData> for LanguageModelMessageValue {
    fn from(value: ImageData) -> Self {
        LanguageModelMessageValue::ImageData(value)
    }
}

impl From<AudioBuffer> for LanguageModelMessageValue {
    fn from(value: AudioBuffer) -> Self {
        LanguageModelMessageValue::AudioBuffer(value)
    }
}

impl From<Vec<u8>> for LanguageModelMessageValue {
    fn from(value: Vec<u8>) -> Self {
        LanguageModelMessageValue::BufferSource(value)
    }
}

impl From<String> for LanguageModelMessageValue {
    fn from(value: String) -> Self {
        LanguageModelMessageValue::String(value)
    }
}

impl From<&str> for LanguageModelMessageValue {
    fn from(value: &str) -> Self {
        LanguageModelMessageValue::String(value.to_string())
    }
}

/// One of the platform's types the union `UrlPatternCompatible` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum UrlPatternCompatible {
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    UrlPatternInit(Box<UrlPatternInit>),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "URLPattern"))]
    UrlPattern(UrlPattern),
}

impl From<String> for UrlPatternCompatible {
    fn from(value: String) -> Self {
        UrlPatternCompatible::String(value)
    }
}

impl From<&str> for UrlPatternCompatible {
    fn from(value: &str) -> Self {
        UrlPatternCompatible::String(value.to_string())
    }
}

impl From<UrlPatternInit> for UrlPatternCompatible {
    fn from(value: UrlPatternInit) -> Self {
        UrlPatternCompatible::UrlPatternInit(Box::new(value))
    }
}

impl From<UrlPattern> for UrlPatternCompatible {
    fn from(value: UrlPattern) -> Self {
        UrlPatternCompatible::UrlPattern(value)
    }
}
