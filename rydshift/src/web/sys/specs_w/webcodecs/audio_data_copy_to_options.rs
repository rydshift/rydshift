// What `webcodecs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `AudioDataCopyToOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct AudioDataCopyToOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "planeIndex"))]
    pub plane_index: u32,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "frameOffset"))]
    pub frame_offset: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "frameCount"))]
    pub frame_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "format"))]
    pub format: Option<AudioSampleFormat>,
}

/// The dictionary `VideoFrameInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct VideoFrameInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "duration"))]
    pub duration: Option<u64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "timestamp"))]
    pub timestamp: Option<i64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "alpha"))]
    pub alpha: Option<AlphaOption>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "visibleRect"))]
    pub visible_rect: Option<DomRectInit>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "rotation"))]
    pub rotation: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "flip"))]
    pub flip: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "displayWidth"))]
    pub display_width: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "displayHeight"))]
    pub display_height: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "metadata"))]
    pub metadata: Option<VideoFrameMetadata>,
}

/// The dictionary `VideoFrameBufferInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct VideoFrameBufferInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "format"))]
    pub format: VideoPixelFormat,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "codedWidth"))]
    pub coded_width: u32,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "codedHeight"))]
    pub coded_height: u32,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "timestamp"))]
    pub timestamp: i64,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "duration"))]
    pub duration: Option<u64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "layout"))]
    pub layout: Option<Vec<PlaneLayout>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "visibleRect"))]
    pub visible_rect: Option<DomRectInit>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "rotation"))]
    pub rotation: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "flip"))]
    pub flip: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "displayWidth"))]
    pub display_width: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "displayHeight"))]
    pub display_height: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "colorSpace"))]
    pub color_space: Option<VideoColorSpaceInit>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "transfer"))]
    pub transfer: Option<Vec<JsValue>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "metadata"))]
    pub metadata: Option<VideoFrameMetadata>,
}

/// The enumeration `VideoPixelFormat`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum VideoPixelFormat {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "I420"))]
    I420,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "I420P10"))]
    I420P10,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "I420P12"))]
    I420P12,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "I420A"))]
    I420A,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "I420AP10"))]
    I420Ap10,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "I420AP12"))]
    I420Ap12,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "I422"))]
    I422,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "I422P10"))]
    I422P10,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "I422P12"))]
    I422P12,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "I422A"))]
    I422A,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "I422AP10"))]
    I422Ap10,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "I422AP12"))]
    I422Ap12,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "I444"))]
    I444,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "I444P10"))]
    I444P10,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "I444P12"))]
    I444P12,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "I444A"))]
    I444A,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "I444AP10"))]
    I444Ap10,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "I444AP12"))]
    I444Ap12,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "NV12"))]
    Nv12,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "RGBA"))]
    Rgba,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "RGBX"))]
    Rgbx,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "BGRA"))]
    Bgra,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "BGRX"))]
    Bgrx,
}

/// The dictionary `VideoFrameMetadata`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct VideoFrameMetadata {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "segments"))]
    pub segments: Option<Vec<Segment>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "backgroundBlur"))]
    pub background_blur: Option<BackgroundBlur>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "backgroundSegmentationMask"))]
    pub background_segmentation_mask: Option<ImageBitmap>,
}

/// The dictionary `VideoFrameCopyToOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct VideoFrameCopyToOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "rect"))]
    pub rect: Option<DomRectInit>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "layout"))]
    pub layout: Option<Vec<PlaneLayout>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "format"))]
    pub format: Option<VideoPixelFormat>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "colorSpace"))]
    pub color_space: Option<PredefinedColorSpace>,
}

/// The dictionary `PlaneLayout`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct PlaneLayout {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "offset"))]
    pub offset: u32,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "stride"))]
    pub stride: u32,
}

/// The dictionary `VideoColorSpaceInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct VideoColorSpaceInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "primaries"))]
    pub primaries: Option<Option<VideoColorPrimaries>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "transfer"))]
    pub transfer: Option<Option<VideoTransferCharacteristics>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "matrix"))]
    pub matrix: Option<Option<VideoMatrixCoefficients>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "fullRange"))]
    pub full_range: Option<Option<bool>>,
}

/// The enumeration `VideoColorPrimaries`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum VideoColorPrimaries {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bt709"))]
    Bt709,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bt470bg"))]
    Bt470Bg,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "smpte170m"))]
    Smpte170M,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bt2020"))]
    Bt2020,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "smpte432"))]
    Smpte432,
}

/// The enumeration `VideoTransferCharacteristics`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum VideoTransferCharacteristics {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bt709"))]
    Bt709,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "smpte170m"))]
    Smpte170M,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "iec61966-2-1"))]
    Iec6196621,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "linear"))]
    Linear,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "pq"))]
    Pq,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "hlg"))]
    Hlg,
}
