// What `webcodecs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl VideoFrame {
    /// `VideoFrame.displayWidth`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame.displayWidth`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "displayWidth"))]
    pub fn display_width(&self) -> u32 {
        match self.absent {}
    }

    /// `VideoFrame.displayHeight`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame.displayHeight`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "displayHeight"))]
    pub fn display_height(&self) -> u32 {
        match self.absent {}
    }

    /// `VideoFrame.duration`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame.duration`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "duration"))]
    pub fn duration(&self) -> Option<u64> {
        match self.absent {}
    }

    /// `VideoFrame.timestamp`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame.timestamp`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "timestamp"))]
    pub fn timestamp(&self) -> i64 {
        match self.absent {}
    }

    /// `VideoFrame.colorSpace`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame.colorSpace`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "colorSpace"))]
    pub fn color_space(&self) -> VideoColorSpace {
        match self.absent {}
    }

    /// `VideoFrame.metadata`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.VideoFrame.metadata`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "metadata", throws))]
    pub fn metadata(
        &self,
        feature: crate::web::sys::features::VideoFrameMetadata,
    ) -> Result<VideoFrameMetadata, InvalidStateError> {
        let _ = feature;
        match self.absent {}
    }

    /// `VideoFrame.allocationSize`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame.allocationSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "allocationSize", throws))]
    pub fn allocation_size(&self) -> Result<u32, VideoFrameAllocationSizeError> {
        match self.absent {}
    }

    /// `VideoFrame.allocationSize`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame.allocationSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "allocationSize", throws))]
    pub fn allocation_size_with_options(
        &self,
        options: &VideoFrameCopyToOptions,
    ) -> Result<u32, VideoFrameAllocationSizeError> {
        let _ = options;
        match self.absent {}
    }

    /// `VideoFrame.copyTo`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame.copyTo`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "copyTo", throws, promise))]
    pub fn copy_to(&self, destination: &[u8]) -> Promised<Result<Vec<PlaneLayout>, JsError>> {
        let _ = destination;
        match self.absent {}
    }

    /// `VideoFrame.copyTo`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame.copyTo`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "copyTo", throws, promise))]
    pub fn copy_to_with_options(
        &self,
        destination: &[u8],
        options: &VideoFrameCopyToOptions,
    ) -> Promised<Result<Vec<PlaneLayout>, JsError>> {
        let _ = (destination, options);
        match self.absent {}
    }
}

impl VideoFrame {
    /// `VideoFrame.clone`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame.clone`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clone", throws))]
    pub fn clone_video_frame(&self) -> Result<VideoFrame, InvalidStateError> {
        match self.absent {}
    }

    /// `VideoFrame.close`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame.close`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close"))]
    pub fn close(&self) {
        match self.absent {}
    }
}

/// `VideoColorSpace`: [MDN](https://developer.mozilla.org/docs/Web/API/VideoColorSpace).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoColorSpace`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "VideoColorSpace"))]
pub struct VideoColorSpace {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for VideoColorSpace {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for VideoColorSpace {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for VideoColorSpace {}

impl Handle for VideoColorSpace {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for VideoColorSpace {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "VideoColorSpace"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
