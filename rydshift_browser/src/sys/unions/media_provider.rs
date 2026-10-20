// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `MediaProvider` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum MediaProvider {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "MediaStream"))]
    MediaStream(MediaStream),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "MediaSource"))]
    MediaSource(MediaSource),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Blob"))]
    Blob(Blob),
}

impl From<MediaStream> for MediaProvider {
    fn from(value: MediaStream) -> Self {
        MediaProvider::MediaStream(value)
    }
}

impl From<MediaSource> for MediaProvider {
    fn from(value: MediaSource) -> Self {
        MediaProvider::MediaSource(value)
    }
}

impl From<Blob> for MediaProvider {
    fn from(value: Blob) -> Self {
        MediaProvider::Blob(value)
    }
}

/// One of the platform's types the union `VideoTrackOrAudioTrackOrTextTrack` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum VideoTrackOrAudioTrackOrTextTrack {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "VideoTrack"))]
    VideoTrack(VideoTrack),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "AudioTrack"))]
    AudioTrack(AudioTrack),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "TextTrack"))]
    TextTrack(TextTrack),
}

impl From<VideoTrack> for VideoTrackOrAudioTrackOrTextTrack {
    fn from(value: VideoTrack) -> Self {
        VideoTrackOrAudioTrackOrTextTrack::VideoTrack(value)
    }
}

impl From<AudioTrack> for VideoTrackOrAudioTrackOrTextTrack {
    fn from(value: AudioTrack) -> Self {
        VideoTrackOrAudioTrackOrTextTrack::AudioTrack(value)
    }
}

impl From<TextTrack> for VideoTrackOrAudioTrackOrTextTrack {
    fn from(value: TextTrack) -> Self {
        VideoTrackOrAudioTrackOrTextTrack::TextTrack(value)
    }
}

/// One of the platform's types the union `ElementOrText` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum ElementOrText {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Element"))]
    Element(Element),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Text"))]
    Text(Text),
}

impl From<Element> for ElementOrText {
    fn from(value: Element) -> Self {
        ElementOrText::Element(value)
    }
}

impl From<Text> for ElementOrText {
    fn from(value: Text) -> Self {
        ElementOrText::Text(value)
    }
}

/// One of the platform's types the union `RenderingContext` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum RenderingContext {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CanvasRenderingContext2D"))]
    CanvasRenderingContext2D(CanvasRenderingContext2D),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ImageBitmapRenderingContext"))]
    ImageBitmapRenderingContext(ImageBitmapRenderingContext),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebGLRenderingContext"))]
    WebGlRenderingContext(WebGlRenderingContext),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebGL2RenderingContext"))]
    WebGl2RenderingContext(WebGl2RenderingContext),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "GPUCanvasContext"))]
    GpuCanvasContext(GpuCanvasContext),
}

impl From<CanvasRenderingContext2D> for RenderingContext {
    fn from(value: CanvasRenderingContext2D) -> Self {
        RenderingContext::CanvasRenderingContext2D(value)
    }
}

impl From<ImageBitmapRenderingContext> for RenderingContext {
    fn from(value: ImageBitmapRenderingContext) -> Self {
        RenderingContext::ImageBitmapRenderingContext(value)
    }
}

impl From<WebGlRenderingContext> for RenderingContext {
    fn from(value: WebGlRenderingContext) -> Self {
        RenderingContext::WebGlRenderingContext(value)
    }
}

impl From<WebGl2RenderingContext> for RenderingContext {
    fn from(value: WebGl2RenderingContext) -> Self {
        RenderingContext::WebGl2RenderingContext(value)
    }
}

impl From<GpuCanvasContext> for RenderingContext {
    fn from(value: GpuCanvasContext) -> Self {
        RenderingContext::GpuCanvasContext(value)
    }
}

/// One of the platform's types the union `StringOrCanvasGradientOrCanvasPattern` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum StringOrCanvasGradientOrCanvasPattern {
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CanvasGradient"))]
    CanvasGradient(CanvasGradient),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CanvasPattern"))]
    CanvasPattern(CanvasPattern),
}

impl From<String> for StringOrCanvasGradientOrCanvasPattern {
    fn from(value: String) -> Self {
        StringOrCanvasGradientOrCanvasPattern::String(value)
    }
}

impl From<&str> for StringOrCanvasGradientOrCanvasPattern {
    fn from(value: &str) -> Self {
        StringOrCanvasGradientOrCanvasPattern::String(value.to_string())
    }
}

impl From<CanvasGradient> for StringOrCanvasGradientOrCanvasPattern {
    fn from(value: CanvasGradient) -> Self {
        StringOrCanvasGradientOrCanvasPattern::CanvasGradient(value)
    }
}

impl From<CanvasPattern> for StringOrCanvasGradientOrCanvasPattern {
    fn from(value: CanvasPattern) -> Self {
        StringOrCanvasGradientOrCanvasPattern::CanvasPattern(value)
    }
}

/// One of the platform's types the union `UnrestrictedDoubleOrDomPointInit` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum UnrestrictedDoubleOrDomPointInit {
    #[cfg_attr(rydshift, rydshift::host(type_of = "number"))]
    UnrestrictedDouble(f64),
    DomPointInit(Box<DomPointInit>),
}

impl From<f64> for UnrestrictedDoubleOrDomPointInit {
    fn from(value: f64) -> Self {
        UnrestrictedDoubleOrDomPointInit::UnrestrictedDouble(value)
    }
}

impl From<DomPointInit> for UnrestrictedDoubleOrDomPointInit {
    fn from(value: DomPointInit) -> Self {
        UnrestrictedDoubleOrDomPointInit::DomPointInit(Box::new(value))
    }
}
