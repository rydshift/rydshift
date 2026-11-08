// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `HtmlOptionElementOrHtmlOptGroupElement` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum HtmlOptionElementOrHtmlOptGroupElement {
    HtmlOptionElement(HtmlOptionElement),
    HtmlOptGroupElement(HtmlOptGroupElement),
}

impl From<HtmlOptionElement> for HtmlOptionElementOrHtmlOptGroupElement {
    fn from(value: HtmlOptionElement) -> Self {
        HtmlOptionElementOrHtmlOptGroupElement::HtmlOptionElement(value)
    }
}

impl From<HtmlOptGroupElement> for HtmlOptionElementOrHtmlOptGroupElement {
    fn from(value: HtmlOptGroupElement) -> Self {
        HtmlOptionElementOrHtmlOptGroupElement::HtmlOptGroupElement(value)
    }
}

/// One of the platform's types the union `HtmlElementOrLong` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum HtmlElementOrLong {
    HtmlElement(HtmlElement),
    Long(i32),
}

impl From<HtmlElement> for HtmlElementOrLong {
    fn from(value: HtmlElement) -> Self {
        HtmlElementOrLong::HtmlElement(value)
    }
}

impl From<i32> for HtmlElementOrLong {
    fn from(value: i32) -> Self {
        HtmlElementOrLong::Long(value)
    }
}

/// One of the platform's types the union `BooleanOrUnrestrictedDoubleOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum BooleanOrUnrestrictedDoubleOrString {
    Boolean(bool),
    UnrestrictedDouble(f64),
    String(String),
}

impl From<bool> for BooleanOrUnrestrictedDoubleOrString {
    fn from(value: bool) -> Self {
        BooleanOrUnrestrictedDoubleOrString::Boolean(value)
    }
}

impl From<f64> for BooleanOrUnrestrictedDoubleOrString {
    fn from(value: f64) -> Self {
        BooleanOrUnrestrictedDoubleOrString::UnrestrictedDouble(value)
    }
}

impl From<String> for BooleanOrUnrestrictedDoubleOrString {
    fn from(value: String) -> Self {
        BooleanOrUnrestrictedDoubleOrString::String(value)
    }
}

impl From<&str> for BooleanOrUnrestrictedDoubleOrString {
    fn from(value: &str) -> Self {
        BooleanOrUnrestrictedDoubleOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `TogglePopoverOptionsOrBoolean` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum TogglePopoverOptionsOrBoolean {
    TogglePopoverOptions(Box<TogglePopoverOptions>),
    Boolean(bool),
}

impl From<TogglePopoverOptions> for TogglePopoverOptionsOrBoolean {
    fn from(value: TogglePopoverOptions) -> Self {
        TogglePopoverOptionsOrBoolean::TogglePopoverOptions(Box::new(value))
    }
}

impl From<bool> for TogglePopoverOptionsOrBoolean {
    fn from(value: bool) -> Self {
        TogglePopoverOptionsOrBoolean::Boolean(value)
    }
}

/// One of the platform's types the union `MediaProvider` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum MediaProvider {
    MediaStream(MediaStream),
    MediaSource(MediaSource),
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
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum VideoTrackOrAudioTrackOrTextTrack {
    VideoTrack(VideoTrack),
    AudioTrack(AudioTrack),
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
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum ElementOrText {
    Element(Element),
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
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum RenderingContext {
    CanvasRenderingContext2D(CanvasRenderingContext2D),
    ImageBitmapRenderingContext(ImageBitmapRenderingContext),
    WebGlRenderingContext(WebGlRenderingContext),
    WebGl2RenderingContext(WebGl2RenderingContext),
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
