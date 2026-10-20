// What `webcodecs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `VideoFrameInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct VideoFrameInit {
    #[cfg_attr(rydshift, rydshift::host(member = "duration"))]
    pub duration: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "timestamp"))]
    pub timestamp: Option<i64>,
    #[cfg_attr(rydshift, rydshift::host(member = "alpha"))]
    pub alpha: Option<AlphaOption>,
    #[cfg_attr(rydshift, rydshift::host(member = "visibleRect"))]
    pub visible_rect: Option<DomRectInit>,
    #[cfg_attr(rydshift, rydshift::host(member = "rotation"))]
    pub rotation: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "flip"))]
    pub flip: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "displayWidth"))]
    pub display_width: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "displayHeight"))]
    pub display_height: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "metadata"))]
    pub metadata: Option<VideoFrameMetadata>,
}

/// The dictionary `VideoFrameBufferInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct VideoFrameBufferInit {
    #[cfg_attr(rydshift, rydshift::host(member = "format"))]
    pub format: VideoPixelFormat,
    #[cfg_attr(rydshift, rydshift::host(member = "codedWidth"))]
    pub coded_width: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "codedHeight"))]
    pub coded_height: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "timestamp"))]
    pub timestamp: i64,
    #[cfg_attr(rydshift, rydshift::host(member = "duration"))]
    pub duration: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "layout"))]
    pub layout: Option<Vec<PlaneLayout>>,
    #[cfg_attr(rydshift, rydshift::host(member = "visibleRect"))]
    pub visible_rect: Option<DomRectInit>,
    #[cfg_attr(rydshift, rydshift::host(member = "rotation"))]
    pub rotation: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "flip"))]
    pub flip: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "displayWidth"))]
    pub display_width: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "displayHeight"))]
    pub display_height: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "colorSpace"))]
    pub color_space: Option<VideoColorSpaceInit>,
    #[cfg_attr(rydshift, rydshift::host(member = "transfer"))]
    pub transfer: Option<Vec<JsValue>>,
    #[cfg_attr(rydshift, rydshift::host(member = "metadata"))]
    pub metadata: Option<VideoFrameMetadata>,
}

/// The enumeration `VideoPixelFormat`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum VideoPixelFormat {
    #[cfg_attr(rydshift, rydshift::host(value = "I420"))]
    I420,
    #[cfg_attr(rydshift, rydshift::host(value = "I420P10"))]
    I420P10,
    #[cfg_attr(rydshift, rydshift::host(value = "I420P12"))]
    I420P12,
    #[cfg_attr(rydshift, rydshift::host(value = "I420A"))]
    I420A,
    #[cfg_attr(rydshift, rydshift::host(value = "I420AP10"))]
    I420Ap10,
    #[cfg_attr(rydshift, rydshift::host(value = "I420AP12"))]
    I420Ap12,
    #[cfg_attr(rydshift, rydshift::host(value = "I422"))]
    I422,
    #[cfg_attr(rydshift, rydshift::host(value = "I422P10"))]
    I422P10,
    #[cfg_attr(rydshift, rydshift::host(value = "I422P12"))]
    I422P12,
    #[cfg_attr(rydshift, rydshift::host(value = "I422A"))]
    I422A,
    #[cfg_attr(rydshift, rydshift::host(value = "I422AP10"))]
    I422Ap10,
    #[cfg_attr(rydshift, rydshift::host(value = "I422AP12"))]
    I422Ap12,
    #[cfg_attr(rydshift, rydshift::host(value = "I444"))]
    I444,
    #[cfg_attr(rydshift, rydshift::host(value = "I444P10"))]
    I444P10,
    #[cfg_attr(rydshift, rydshift::host(value = "I444P12"))]
    I444P12,
    #[cfg_attr(rydshift, rydshift::host(value = "I444A"))]
    I444A,
    #[cfg_attr(rydshift, rydshift::host(value = "I444AP10"))]
    I444Ap10,
    #[cfg_attr(rydshift, rydshift::host(value = "I444AP12"))]
    I444Ap12,
    #[cfg_attr(rydshift, rydshift::host(value = "NV12"))]
    Nv12,
    #[cfg_attr(rydshift, rydshift::host(value = "RGBA"))]
    Rgba,
    #[cfg_attr(rydshift, rydshift::host(value = "RGBX"))]
    Rgbx,
    #[cfg_attr(rydshift, rydshift::host(value = "BGRA"))]
    Bgra,
    #[cfg_attr(rydshift, rydshift::host(value = "BGRX"))]
    Bgrx,
}

/// The dictionary `VideoFrameMetadata`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct VideoFrameMetadata {
    #[cfg_attr(rydshift, rydshift::host(member = "segments"))]
    pub segments: Option<Vec<Segment>>,
    #[cfg_attr(rydshift, rydshift::host(member = "backgroundBlur"))]
    pub background_blur: Option<BackgroundBlur>,
    #[cfg_attr(rydshift, rydshift::host(member = "backgroundSegmentationMask"))]
    pub background_segmentation_mask: Option<ImageBitmap>,
}

/// The dictionary `VideoFrameCopyToOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct VideoFrameCopyToOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "rect"))]
    pub rect: Option<DomRectInit>,
    #[cfg_attr(rydshift, rydshift::host(member = "layout"))]
    pub layout: Option<Vec<PlaneLayout>>,
    #[cfg_attr(rydshift, rydshift::host(member = "format"))]
    pub format: Option<VideoPixelFormat>,
    #[cfg_attr(rydshift, rydshift::host(member = "colorSpace"))]
    pub color_space: Option<PredefinedColorSpace>,
}

/// The dictionary `PlaneLayout`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct PlaneLayout {
    #[cfg_attr(rydshift, rydshift::host(member = "offset"))]
    pub offset: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "stride"))]
    pub stride: u32,
}

/// The dictionary `VideoColorSpaceInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct VideoColorSpaceInit {
    #[cfg_attr(rydshift, rydshift::host(member = "primaries"))]
    pub primaries: Option<Option<VideoColorPrimaries>>,
    #[cfg_attr(rydshift, rydshift::host(member = "transfer"))]
    pub transfer: Option<Option<VideoTransferCharacteristics>>,
    #[cfg_attr(rydshift, rydshift::host(member = "matrix"))]
    pub matrix: Option<Option<VideoMatrixCoefficients>>,
    #[cfg_attr(rydshift, rydshift::host(member = "fullRange"))]
    pub full_range: Option<Option<bool>>,
}

/// The enumeration `VideoColorPrimaries`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum VideoColorPrimaries {
    #[cfg_attr(rydshift, rydshift::host(value = "bt709"))]
    Bt709,
    #[cfg_attr(rydshift, rydshift::host(value = "bt470bg"))]
    Bt470Bg,
    #[cfg_attr(rydshift, rydshift::host(value = "smpte170m"))]
    Smpte170M,
    #[cfg_attr(rydshift, rydshift::host(value = "bt2020"))]
    Bt2020,
    #[cfg_attr(rydshift, rydshift::host(value = "smpte432"))]
    Smpte432,
}

/// The enumeration `VideoTransferCharacteristics`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum VideoTransferCharacteristics {
    #[cfg_attr(rydshift, rydshift::host(value = "bt709"))]
    Bt709,
    #[cfg_attr(rydshift, rydshift::host(value = "smpte170m"))]
    Smpte170M,
    #[cfg_attr(rydshift, rydshift::host(value = "iec61966-2-1"))]
    Iec6196621,
    #[cfg_attr(rydshift, rydshift::host(value = "linear"))]
    Linear,
    #[cfg_attr(rydshift, rydshift::host(value = "pq"))]
    Pq,
    #[cfg_attr(rydshift, rydshift::host(value = "hlg"))]
    Hlg,
}

/// The enumeration `VideoMatrixCoefficients`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum VideoMatrixCoefficients {
    #[cfg_attr(rydshift, rydshift::host(value = "rgb"))]
    Rgb,
    #[cfg_attr(rydshift, rydshift::host(value = "bt709"))]
    Bt709,
    #[cfg_attr(rydshift, rydshift::host(value = "bt470bg"))]
    Bt470Bg,
    #[cfg_attr(rydshift, rydshift::host(value = "smpte170m"))]
    Smpte170M,
    #[cfg_attr(rydshift, rydshift::host(value = "bt2020-ncl"))]
    Bt2020Ncl,
}
