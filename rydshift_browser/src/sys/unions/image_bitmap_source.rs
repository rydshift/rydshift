// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `ImageBitmapSource` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum ImageBitmapSource {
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
}

impl From<HtmlImageElement> for ImageBitmapSource {
    fn from(value: HtmlImageElement) -> Self {
        ImageBitmapSource::HtmlImageElement(value)
    }
}

impl From<SvgImageElement> for ImageBitmapSource {
    fn from(value: SvgImageElement) -> Self {
        ImageBitmapSource::SvgImageElement(value)
    }
}

impl From<HtmlVideoElement> for ImageBitmapSource {
    fn from(value: HtmlVideoElement) -> Self {
        ImageBitmapSource::HtmlVideoElement(value)
    }
}

impl From<HtmlCanvasElement> for ImageBitmapSource {
    fn from(value: HtmlCanvasElement) -> Self {
        ImageBitmapSource::HtmlCanvasElement(value)
    }
}

impl From<ImageBitmap> for ImageBitmapSource {
    fn from(value: ImageBitmap) -> Self {
        ImageBitmapSource::ImageBitmap(value)
    }
}

impl From<OffscreenCanvas> for ImageBitmapSource {
    fn from(value: OffscreenCanvas) -> Self {
        ImageBitmapSource::OffscreenCanvas(value)
    }
}

impl From<VideoFrame> for ImageBitmapSource {
    fn from(value: VideoFrame) -> Self {
        ImageBitmapSource::VideoFrame(value)
    }
}

impl From<Blob> for ImageBitmapSource {
    fn from(value: Blob) -> Self {
        ImageBitmapSource::Blob(value)
    }
}

impl From<ImageData> for ImageBitmapSource {
    fn from(value: ImageData) -> Self {
        ImageBitmapSource::ImageData(value)
    }
}

/// One of the platform's types the union `CanvasImageSource` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum CanvasImageSource {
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

/// One of the platform's types the union `HeadersInit` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum HeadersInit {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Array"))]
    StringSequenceSequence(Vec<Vec<String>>),
    StringRecord(Vec<(String, String)>),
}

impl From<Vec<Vec<String>>> for HeadersInit {
    fn from(value: Vec<Vec<String>>) -> Self {
        HeadersInit::StringSequenceSequence(value)
    }
}

impl From<Vec<(String, String)>> for HeadersInit {
    fn from(value: Vec<(String, String)>) -> Self {
        HeadersInit::StringRecord(value)
    }
}
