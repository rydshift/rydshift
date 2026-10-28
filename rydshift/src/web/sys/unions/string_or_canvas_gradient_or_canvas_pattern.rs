// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `StringOrCanvasGradientOrCanvasPattern` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum StringOrCanvasGradientOrCanvasPattern {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CanvasGradient"))]
    CanvasGradient(CanvasGradient),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CanvasPattern"))]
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

/// One of the platform's types the union `CanvasImageSource` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum CanvasImageSource {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLImageElement"))]
    HtmlImageElement(HtmlImageElement),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGImageElement"))]
    SvgImageElement(SvgImageElement),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLVideoElement"))]
    HtmlVideoElement(HtmlVideoElement),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLCanvasElement"))]
    HtmlCanvasElement(HtmlCanvasElement),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ImageBitmap"))]
    ImageBitmap(ImageBitmap),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "OffscreenCanvas"))]
    OffscreenCanvas(OffscreenCanvas),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "VideoFrame"))]
    VideoFrame(VideoFrame),
}

impl From<HtmlImageElement> for CanvasImageSource {
    fn from(value: HtmlImageElement) -> Self {
        CanvasImageSource::HtmlImageElement(value)
    }
}

impl From<SvgImageElement> for CanvasImageSource {
    fn from(value: SvgImageElement) -> Self {
        CanvasImageSource::SvgImageElement(value)
    }
}

impl From<HtmlVideoElement> for CanvasImageSource {
    fn from(value: HtmlVideoElement) -> Self {
        CanvasImageSource::HtmlVideoElement(value)
    }
}

impl From<HtmlCanvasElement> for CanvasImageSource {
    fn from(value: HtmlCanvasElement) -> Self {
        CanvasImageSource::HtmlCanvasElement(value)
    }
}

impl From<ImageBitmap> for CanvasImageSource {
    fn from(value: ImageBitmap) -> Self {
        CanvasImageSource::ImageBitmap(value)
    }
}

impl From<OffscreenCanvas> for CanvasImageSource {
    fn from(value: OffscreenCanvas) -> Self {
        CanvasImageSource::OffscreenCanvas(value)
    }
}

impl From<VideoFrame> for CanvasImageSource {
    fn from(value: VideoFrame) -> Self {
        CanvasImageSource::VideoFrame(value)
    }
}

/// One of the platform's types the union `UnrestrictedDoubleOrDomPointInit` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum UnrestrictedDoubleOrDomPointInit {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "number"))]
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

/// One of the platform's types the union `UnrestrictedDoubleOrDomPointInitOrValueSequence` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum UnrestrictedDoubleOrDomPointInitOrValueSequence {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "number"))]
    UnrestrictedDouble(f64),
    DomPointInit(Box<DomPointInit>),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Array"))]
    ValueSequence(Vec<UnrestrictedDoubleOrDomPointInit>),
}

impl From<f64> for UnrestrictedDoubleOrDomPointInitOrValueSequence {
    fn from(value: f64) -> Self {
        UnrestrictedDoubleOrDomPointInitOrValueSequence::UnrestrictedDouble(value)
    }
}

impl From<DomPointInit> for UnrestrictedDoubleOrDomPointInitOrValueSequence {
    fn from(value: DomPointInit) -> Self {
        UnrestrictedDoubleOrDomPointInitOrValueSequence::DomPointInit(Box::new(value))
    }
}

impl From<Vec<UnrestrictedDoubleOrDomPointInit>>
    for UnrestrictedDoubleOrDomPointInitOrValueSequence
{
    fn from(value: Vec<UnrestrictedDoubleOrDomPointInit>) -> Self {
        UnrestrictedDoubleOrDomPointInitOrValueSequence::ValueSequence(value)
    }
}

/// One of the platform's types the union `Path2DOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum Path2DOrString {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Path2D"))]
    Path2D(Path2D),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
}

impl From<Path2D> for Path2DOrString {
    fn from(value: Path2D) -> Self {
        Path2DOrString::Path2D(value)
    }
}

impl From<String> for Path2DOrString {
    fn from(value: String) -> Self {
        Path2DOrString::String(value)
    }
}

impl From<&str> for Path2DOrString {
    fn from(value: &str) -> Self {
        Path2DOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `HtmlCanvasElementOrOffscreenCanvas` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum HtmlCanvasElementOrOffscreenCanvas {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLCanvasElement"))]
    HtmlCanvasElement(HtmlCanvasElement),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "OffscreenCanvas"))]
    OffscreenCanvas(OffscreenCanvas),
}

impl From<HtmlCanvasElement> for HtmlCanvasElementOrOffscreenCanvas {
    fn from(value: HtmlCanvasElement) -> Self {
        HtmlCanvasElementOrOffscreenCanvas::HtmlCanvasElement(value)
    }
}

impl From<OffscreenCanvas> for HtmlCanvasElementOrOffscreenCanvas {
    fn from(value: OffscreenCanvas) -> Self {
        HtmlCanvasElementOrOffscreenCanvas::OffscreenCanvas(value)
    }
}
